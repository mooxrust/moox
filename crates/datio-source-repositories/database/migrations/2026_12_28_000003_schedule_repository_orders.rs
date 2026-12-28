use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE repositories.orders
             ADD COLUMN due_at timestamptz NOT NULL DEFAULT now(),
             ADD COLUMN attempts integer NOT NULL DEFAULT 0;
         UPDATE repositories.orders
             SET due_at = coalesce(fetched_at + interval '30 days', created_at);
         DROP INDEX repositories.orders_pending;
         CREATE INDEX orders_pending ON repositories.orders (host) WHERE fetched_at IS NULL;
         CREATE INDEX orders_due ON repositories.orders (host, due_at, id);",
    )
    .unprepared()
    .await?;
    Ok(())
}
