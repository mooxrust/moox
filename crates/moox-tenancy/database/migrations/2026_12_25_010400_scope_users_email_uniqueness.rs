use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("users").await? {
        return Ok(());
    }
    tx.query("ALTER TABLE users DROP CONSTRAINT IF EXISTS users_email_unique")
        .statement()
        .await?;
    tx.query("DROP INDEX IF EXISTS users_email_unique")
        .statement()
        .await?;
    tx.query("CREATE UNIQUE INDEX IF NOT EXISTS users_super_admin_email ON users (email) WHERE super_admin = true")
        .statement()
        .await?;
    tx.query("CREATE UNIQUE INDEX IF NOT EXISTS users_tenant_email ON users (tenant_id, email) WHERE super_admin = false")
        .statement()
        .await?;
    Ok(())
}
