use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("moox_tenancy_tenants", |table| {
            table.string("id").primary();
            table.string("name");
            table.boolean("down").default(false);
        })
        .await?;
    tx.schema()
        .create("moox_tenancy_domains", |table| {
            table.string("host").primary();
            table.string("tenant_id");
        })
        .await?;
    tx.schema()
        .create("moox_tenancy_audit", |table| {
            table.id();
            table.string("action");
            table.big_integer("actor_id");
            table.string("tenant_id").nullable();
            table.text("detail");
        })
        .await?;
    tx.schema()
        .create("moox_tenancy_activity", |table| {
            table.id();
            table.string("tenant_id");
            table.string("action");
            table.big_integer("actor_id");
            table.text("detail");
        })
        .await?;
    tx.schema()
        .create("moox_tenancy_settings", |table| {
            table.string("key").primary();
            table.text("value");
        })
        .await?;
    tx.schema()
        .create("moox_tenancy_impersonation_tokens", |table| {
            table.string("token").primary();
            table.string("tenant_id");
            table.big_integer("user_id");
            table.big_integer("actor_id");
            table.big_integer("expires_at");
            table.boolean("consumed").default(false);
        })
        .await
}
