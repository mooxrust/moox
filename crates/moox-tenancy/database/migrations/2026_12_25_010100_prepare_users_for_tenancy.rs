use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("users").await? {
        tx.schema()
            .create("users", |table| {
                table.id();
                table.string("name");
                table.string("email");
                table.string("password");
                table.string("remember_token").nullable();
                table.string("tenant_id").nullable();
                table.boolean("super_admin").default(false);
                table.boolean("admin").default(false);
                table.boolean("disabled").default(false);
            })
            .await?;
    } else {
        if !tx.schema().has_column("users", "tenant_id").await? {
            tx.schema()
                .alter("users", |table| {
                    table.string("tenant_id").nullable();
                    table.boolean("super_admin").default(false);
                    table.boolean("admin").default(false);
                    table.boolean("disabled").default(false);
                })
                .await?;
        }
        tx.query("ALTER TABLE users DROP CONSTRAINT IF EXISTS users_email_unique")
            .statement()
            .await?;
        tx.query("DROP INDEX IF EXISTS users_email_unique")
            .statement()
            .await?;
    }
    tx.query("CREATE UNIQUE INDEX IF NOT EXISTS users_super_admin_email ON users (email) WHERE super_admin = true")
        .statement()
        .await?;
    tx.query("CREATE UNIQUE INDEX IF NOT EXISTS users_tenant_email ON users (tenant_id, email) WHERE super_admin = false")
        .statement()
        .await?;
    Ok(())
}
