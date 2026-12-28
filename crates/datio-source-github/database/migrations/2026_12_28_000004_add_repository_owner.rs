use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE github.repositories
             ADD COLUMN owner_id bigint,
             ADD COLUMN owner_type text;
         UPDATE github.repositories
             SET owner_id = (data->'owner'->>'id')::bigint, owner_type = data->'owner'->>'type';
         CREATE INDEX repositories_owner ON github.repositories (owner_id);",
    )
    .unprepared()
    .await?;
    Ok(())
}
