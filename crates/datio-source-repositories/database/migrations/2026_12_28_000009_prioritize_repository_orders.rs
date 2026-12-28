use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE repositories.orders ADD COLUMN priority integer NOT NULL DEFAULT 0;
         DROP INDEX repositories.orders_due;
         CREATE INDEX orders_due ON repositories.orders (host, priority DESC, due_at, id);",
    )
    .unprepared()
    .await?;
    Ok(())
}
