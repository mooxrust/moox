use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE repositories.order_sources (
             order_id bigint NOT NULL REFERENCES repositories.orders (id),
             source text NOT NULL,
             reported_at timestamptz NOT NULL DEFAULT now(),
             PRIMARY KEY (order_id, source)
         );
         INSERT INTO repositories.order_sources (order_id, source, reported_at)
             SELECT id, reported_from, created_at FROM repositories.orders;",
    )
    .unprepared()
    .await?;
    Ok(())
}
