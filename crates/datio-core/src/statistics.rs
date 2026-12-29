use laravel::{Error, Result, db};

use crate::{
    Settings,
    sources::{self, SourceDriver},
    store,
};

#[derive(db::FromRow)]
struct Usage {
    rows: i64,
    bytes: i64,
}

/// Calculates the statistics of every enabled source. A source that fails keeps its last values
/// and does not stop the others.
pub(crate) async fn refresh() -> Result<()> {
    let mut failure = None;
    for driver in sources::drivers() {
        store::register(&driver).await?;
        if !(driver.enabled)() {
            continue;
        }
        if let Err(error) = refresh_source(&driver).await {
            failed(&driver, &error.to_string()).await?;
            failure = failure.or(Some(error));
        }
    }
    failure.map_or(Ok(()), Err)
}

async fn refresh_source(driver: &SourceDriver) -> Result<()> {
    let usage = usage(driver.statistics.schema).await?;
    let id = &driver.definition.id;
    let platform = laravel::config().section::<Settings>().platform_id.clone();
    let (key, label) = (driver.statistics.key, driver.statistics.label);
    let Usage { rows, bytes } = usage;
    let at = laravel::now().timestamp();
    db::transaction(async |_| {
        let status_id: i64 = db::query!(
            "UPDATE datio.source_statuses SET statistics_error_at=NULL, statistics_error_message=NULL
             WHERE source_id={id}::uuid AND platform_id={platform}::uuid RETURNING id"
        )
        .scalar()
        .await?
        .ok_or_else(|| Error::msg("Source is not registered"))?;
        db::query!("DELETE FROM datio.source_statistics WHERE source_status_id={status_id}")
            .statement()
            .await?;
        db::query!(
            "INSERT INTO datio.source_statistics (source_status_id,key,label,value,unit,accuracy,observed_at)
             VALUES
               ({status_id},{key},{label},
                (SELECT value FROM datio.source_metrics
                 WHERE source_status_id={status_id} AND key='records_total'),'records','exact',{at}),
               ({status_id},'rows_total','Records',{rows},'records','estimated',{at}),
               ({status_id},'bytes_total','Size',{bytes},'bytes','exact',{at})"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await
}

/// Reads the Postgres catalog instead of the tables, so the cost does not grow with the rows.
/// Partitions are counted, their parent table holds nothing itself. A table that was never
/// analyzed has no row estimate yet and uses the live row counter.
async fn usage(schema: &str) -> Result<Usage> {
    db::query!(
        "SELECT
           coalesce(sum(CASE WHEN c.reltuples < 0 THEN pg_stat_get_live_tuples(c.oid)
                             ELSE c.reltuples::float8::bigint END),0)::bigint AS rows,
           coalesce(sum(pg_total_relation_size(c.oid)),0)::bigint AS bytes
         FROM pg_namespace n
         LEFT JOIN pg_class c ON c.relnamespace=n.oid AND c.relkind IN ('r','m')
         WHERE n.nspname={schema}
         GROUP BY n.oid"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| Error::msg(format!("Database schema {schema} does not exist")))
}

async fn failed(driver: &SourceDriver, message: &str) -> Result<()> {
    laravel::report(Error::msg(format!(
        "Statistics of {} failed: {message}",
        driver.definition.key
    )));
    let id = &driver.definition.id;
    let platform = laravel::config().section::<Settings>().platform_id.clone();
    let at = laravel::now().timestamp();
    db::query!(
        "UPDATE datio.source_statuses SET statistics_error_at={at},
           statistics_error_message='Statistics could not be calculated; previous values retained'
         WHERE source_id={id}::uuid AND platform_id={platform}::uuid"
    )
    .statement()
    .await?;
    Ok(())
}
