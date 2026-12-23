use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        CREATE SEQUENCE crates_io.local_id AS integer INCREMENT BY -1 MINVALUE -2147483648 START WITH -1;
        ALTER TABLE crates_io.crates ADD COLUMN removed_at timestamptz;
        CREATE UNIQUE INDEX crates_canonical_name ON crates_io.crates (lower(replace(name, '-', '_')));
        ALTER TABLE crates_io.categories ALTER COLUMN path DROP NOT NULL, ADD UNIQUE (slug);
        ALTER TABLE crates_io.keywords ADD UNIQUE (keyword);
        ALTER TABLE crates_io.teams ALTER COLUMN github_id DROP NOT NULL, ALTER COLUMN org_id DROP NOT NULL;
        ALTER TABLE crates_io.crate_owners ALTER COLUMN created_at DROP NOT NULL;
        ALTER TABLE crates_io.dependencies ALTER COLUMN crate_id DROP NOT NULL, ADD COLUMN target_name text;
        CREATE INDEX dependencies_unresolved ON crates_io.dependencies (target_name) WHERE crate_id IS NULL;
        ALTER TABLE crates_io.versions ADD COLUMN pending_details boolean NOT NULL DEFAULT false;
        CREATE INDEX versions_pending_details ON crates_io.versions (id) WHERE pending_details;

        CREATE TABLE crates_io.sync_state (
            name text PRIMARY KEY, through_at timestamptz, scan_head timestamptz, next_page text,
            last_id integer, finished_at timestamptz
        );
        CREATE TABLE crates_io.api_requests (
            singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
            next_at timestamptz NOT NULL DEFAULT '-infinity'
        );
        INSERT INTO crates_io.api_requests DEFAULT VALUES;
        CREATE TABLE crates_io.pending_crates (
            name text PRIMARY KEY, requested_at timestamptz NOT NULL, processed_at timestamptz
        );
        CREATE INDEX pending_crate_refresh ON crates_io.pending_crates (requested_at, name)
            WHERE processed_at IS NULL OR processed_at < requested_at;
        "#,
    )
    .unprepared()
    .await?;
    Ok(())
}
