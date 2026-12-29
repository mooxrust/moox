use laravel::{Error, Result, db, time::Timestamp};
use serde_json::Value;

use crate::{
    Settings,
    sources::{self, Observation, Progress, SourceDefinition, SourceDriver},
};

pub async fn register_sources() -> Result<()> {
    for driver in sources::drivers() {
        register(&driver).await?;
    }
    Ok(())
}

pub(crate) async fn register(driver: &SourceDriver) -> Result<()> {
    let id = &driver.definition.id;
    let platform = laravel::config().section::<Settings>().platform_id.clone();
    let enabled = (driver.enabled)();
    db::transaction(async |_| {
        upsert_definition(&driver.definition).await?;
        db::query!(
            "INSERT INTO datio.source_statuses (source_id,platform_id,definition_revision,enabled)
             SELECT id, {platform}::uuid, revision, {enabled} FROM datio.sources WHERE id={id}::uuid
             ON CONFLICT (source_id,platform_id) DO UPDATE SET enabled=excluded.enabled"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await
}

pub async fn upsert_definition(source: &SourceDefinition) -> Result<()> {
    source.validate()?;
    let definition = serde_json::to_value(source).map_err(|error| Error::msg(error.to_string()))?;
    db::query!(
            "INSERT INTO datio.sources
             (id,key,name,description,homepage_url,operator,implementation,definition_version,revision,access,licenses,rate_limits,configuration)
             SELECT id,key,name,description,homepage_url,operator,implementation,definition_version,revision,access,licenses,rate_limits,configuration
             FROM jsonb_populate_record(NULL::datio.sources, {definition}::jsonb)
             ON CONFLICT (id) DO UPDATE SET
               key=excluded.key, name=excluded.name, description=excluded.description,
               homepage_url=excluded.homepage_url, operator=excluded.operator, implementation=excluded.implementation,
               definition_version=excluded.definition_version, revision=excluded.revision, access=excluded.access,
               licenses=excluded.licenses, rate_limits=excluded.rate_limits, configuration=excluded.configuration,
               updated_at=now()
             WHERE datio.sources.revision < excluded.revision"
    ).statement().await?;
    Ok(())
}

pub(crate) async fn begin(id: &str, at: Timestamp) -> Result<()> {
    let platform = laravel::config().section::<Settings>().platform_id.clone();
    db::query!(
        "UPDATE datio.source_statuses SET collection_attempted_at={at}
         WHERE source_id={id}::uuid AND platform_id={platform}::uuid
           AND (collection_attempted_at IS NULL OR collection_attempted_at <= {at})"
    )
    .statement()
    .await?;
    Ok(())
}

pub(crate) async fn save(
    id: &str,
    attempted_at: Timestamp,
    mut observation: Observation,
) -> Result<()> {
    observation.validate()?;
    let config = laravel::config();
    let platform = &config.section::<Settings>().platform_id;
    let at = laravel::now().timestamp();
    db::transaction(async |_| {
        let status_id: Option<i64> = db::query!(
            "SELECT id FROM datio.source_statuses
             WHERE source_id={id}::uuid AND platform_id={platform}::uuid
               AND collection_attempted_at={attempted_at} FOR UPDATE"
        ).scalar().await?;
        let Some(status_id) = status_id else { return Ok(()); };
        let previous: Vec<db::Json<Progress>> = db::query!(
            "SELECT to_jsonb(p) FROM datio.source_progress p WHERE source_status_id={status_id}"
        ).select_as().await?;
        for progress in &mut observation.progress {
            let before = previous.iter().find(|old| old.key == progress.key).map(|old| &old.0);
            progress.calculate(before, at);
        }
        for metric in &mut observation.metrics {
            metric.observed_at = Some(at);
        }
        let body = serde_json::to_value(&observation).map_err(|error| Error::msg(error.to_string()))?;
        db::query!(
            "UPDATE datio.source_statuses SET
               mode={body}::jsonb->>'mode', phase={body}::jsonb->>'phase',
               health={body}::jsonb->>'health', observed_at={at}, collected_at={at},
               definition_revision=(SELECT revision FROM datio.sources WHERE id={id}::uuid),
               last_success_at=({body}::jsonb->>'last_success_at')::timestamptz,
               last_error_at=({body}::jsonb->>'last_error_at')::timestamptz,
               error_code={body}::jsonb->>'error_code', error_message={body}::jsonb->>'error_message',
               collection_error_at=NULL, collection_error_code=NULL, collection_error_message=NULL
             WHERE id={status_id}"
        ).statement().await?;
        db::query!("DELETE FROM datio.source_metrics WHERE source_status_id={status_id}").statement().await?;
        db::query!("DELETE FROM datio.source_progress WHERE source_status_id={status_id}").statement().await?;
        db::query!(
            "INSERT INTO datio.source_metrics (source_status_id,key,value,unit,accuracy,observed_at)
             SELECT {status_id},key,value,unit,accuracy,observed_at
             FROM jsonb_to_recordset({body}::jsonb->'metrics')
               m(key text,value bigint,unit text,accuracy text,observed_at timestamptz)"
        ).statement().await?;
        db::query!(
            "INSERT INTO datio.source_progress
             (source_status_id,key,mode,state,unit,run_key,completed_units,total_units,percent,rate_per_second,eta_seconds,observed_at)
             SELECT {status_id},key,mode,state,unit,run_key,completed_units,total_units,percent,rate_per_second,eta_seconds,observed_at
             FROM jsonb_to_recordset({body}::jsonb->'progress')
               p(key text,mode text,state text,unit text,run_key text,completed_units bigint,total_units bigint,
                 percent double precision,rate_per_second double precision,eta_seconds bigint,observed_at timestamptz)"
        ).statement().await?;
        Ok(())
    }).await
}

pub(crate) async fn failed(id: &str, attempted_at: Timestamp) -> Result<()> {
    let platform = laravel::config().section::<Settings>().platform_id.clone();
    let at = laravel::now().timestamp();
    db::query!(
        "UPDATE datio.source_statuses SET collection_error_at={at},
           collection_error_code='collection_failed',
           collection_error_message='Status collection failed; previous observation retained'
         WHERE source_id={id}::uuid AND platform_id={platform}::uuid AND collection_attempted_at={attempted_at}"
    ).statement().await?;
    Ok(())
}

pub(crate) async fn disabled(id: &str, attempted_at: Timestamp) -> Result<()> {
    let platform = laravel::config().section::<Settings>().platform_id.clone();
    let at = laravel::now().timestamp();
    db::transaction(async |_| {
        let status_id = db::query!(
            "UPDATE datio.source_statuses SET mode='disabled',phase=NULL,enabled=false,observed_at={at},
               collection_error_at=NULL,collection_error_code=NULL,collection_error_message=NULL
             WHERE source_id={id}::uuid AND platform_id={platform}::uuid
               AND collection_attempted_at={attempted_at} RETURNING id"
        ).scalar::<i64>().await?;
        if let Some(status_id) = status_id {
            db::query!(
                "UPDATE datio.source_progress SET state='paused',rate_per_second=NULL,eta_seconds=NULL
                 WHERE source_status_id={status_id} AND state='running'"
            ).statement().await?;
        }
        Ok(())
    }).await
}

pub(crate) async fn read(key: Option<&str>, platform: Option<&str>) -> Result<Vec<Value>> {
    let before = laravel::now().timestamp().as_second()
        - i64::from(laravel::config().section::<Settings>().stale_seconds);
    db::query!(
        "SELECT jsonb_build_object(
             'source',to_jsonb(s),
             'status',CASE WHEN st.id IS NULL THEN NULL ELSE to_jsonb(st) END,
             'stale',CASE WHEN st.id IS NULL THEN true ELSE
                st.enabled AND (st.collected_at IS NULL OR extract(epoch FROM st.collected_at) < {before}) END,
             'metrics',coalesce((SELECT jsonb_agg(to_jsonb(m) ORDER BY m.key)
                                FROM datio.source_metrics m WHERE m.source_status_id=st.id),'[]'::jsonb),
             'progress',coalesce((SELECT jsonb_agg(to_jsonb(p) ORDER BY p.key)
                                 FROM datio.source_progress p WHERE p.source_status_id=st.id),'[]'::jsonb),
             'statistics',coalesce((SELECT jsonb_agg(to_jsonb(v) ORDER BY v.key)
                                   FROM datio.source_statistics v WHERE v.source_status_id=st.id),'[]'::jsonb))
         FROM datio.sources s
         LEFT JOIN datio.source_statuses st ON st.source_id=s.id AND ({platform}::text IS NULL OR st.platform_id={platform}::uuid)
         WHERE ({key}::text IS NULL OR s.key={key})
         ORDER BY s.key,st.platform_id"
    ).select_as().await
}
