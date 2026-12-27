use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("users").await? {
        return Ok(());
    }
    if !tx.schema().has_column("users", "admin").await? {
        tx.schema()
            .alter("users", |table| {
                table.boolean("admin").default(false);
            })
            .await?;
    }
    Ok(())
}
