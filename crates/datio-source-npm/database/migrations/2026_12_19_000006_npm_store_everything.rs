use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE npm_registry.packages
             ADD COLUMN document jsonb,
             ADD COLUMN time jsonb,
             ADD COLUMN downloads_raw jsonb,
             ADD COLUMN change_extra jsonb;
         -- Earlier imports kept only a whitelist of fields; fetch every package again to capture the full document.
         UPDATE npm_registry.packages SET details_pending = true, details_after = '-infinity' WHERE NOT deleted;",
    )
    .unprepared()
    .await?;
    Ok(())
}
