use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        DROP SCHEMA IF EXISTS crates_io CASCADE;
        CREATE SCHEMA crates_io;

        CREATE TABLE crates_io.categories (
            id integer PRIMARY KEY, category text NOT NULL, slug text NOT NULL,
            description text NOT NULL, crates_cnt integer NOT NULL,
            created_at timestamptz NOT NULL, path text NOT NULL
        );
        CREATE TABLE crates_io.crate_downloads (
            crate_id integer PRIMARY KEY, downloads bigint NOT NULL
        );
        CREATE TABLE crates_io.crates (
            id integer PRIMARY KEY, name text NOT NULL UNIQUE,
            updated_at timestamptz NOT NULL, created_at timestamptz NOT NULL,
            description text, homepage text, documentation text, readme text, repository text,
            max_upload_size integer, max_features smallint, trustpub_only boolean NOT NULL
        );
        CREATE TABLE crates_io.keywords (
            id integer PRIMARY KEY, keyword text NOT NULL, crates_cnt integer NOT NULL,
            created_at timestamptz NOT NULL
        );
        CREATE TABLE crates_io.metadata (total_downloads bigint NOT NULL);
        CREATE TABLE crates_io.oauth_github (
            account_id bigint PRIMARY KEY, user_id integer NOT NULL, login text NOT NULL, avatar text
        );
        CREATE TABLE crates_io.reserved_crate_names (name text PRIMARY KEY);
        CREATE TABLE crates_io.reserved_usernames (username text PRIMARY KEY);
        CREATE TABLE crates_io.teams (
            id integer PRIMARY KEY, login text NOT NULL, github_id integer NOT NULL,
            name text, avatar text, org_id integer NOT NULL
        );
        CREATE TABLE crates_io.users (
            id integer PRIMARY KEY, name text, username text NOT NULL, created_at timestamptz
        );
        CREATE TABLE crates_io.crates_categories (
            crate_id integer NOT NULL, category_id integer NOT NULL, PRIMARY KEY (crate_id, category_id)
        );
        CREATE TABLE crates_io.crates_keywords (
            crate_id integer NOT NULL, keyword_id integer NOT NULL, PRIMARY KEY (crate_id, keyword_id)
        );
        CREATE TABLE crates_io.crate_owners (
            crate_id integer NOT NULL, owner_id integer NOT NULL, created_at timestamptz NOT NULL,
            created_by integer, owner_kind integer NOT NULL, PRIMARY KEY (crate_id, owner_id, owner_kind)
        );
        CREATE TABLE crates_io.deleted_crates (
            id integer PRIMARY KEY, name text NOT NULL, created_at timestamptz NOT NULL,
            deleted_at timestamptz NOT NULL, deleted_by integer, message text, available_at timestamptz NOT NULL
        );
        CREATE TABLE crates_io.versions (
            id integer PRIMARY KEY, crate_id integer NOT NULL, num text NOT NULL, num_no_build text NOT NULL,
            updated_at timestamptz NOT NULL, created_at timestamptz NOT NULL, downloads integer NOT NULL,
            features jsonb NOT NULL, yanked boolean NOT NULL, license text, crate_size integer NOT NULL,
            published_by integer, links text, rust_version text, has_lib boolean, bin_names text[],
            edition text, description text, homepage text, documentation text, repository text,
            categories text[] NOT NULL, keywords text[] NOT NULL, tar_sha256 bytea NOT NULL,
            zip_sha256 bytea, zip_json_sha256 bytea, UNIQUE (crate_id, num_no_build)
        );
        CREATE TABLE crates_io.default_versions (
            crate_id integer PRIMARY KEY, version_id integer NOT NULL, num_versions integer
        );
        CREATE TABLE crates_io.dependencies (
            id integer PRIMARY KEY, version_id integer NOT NULL, crate_id integer NOT NULL,
            req text NOT NULL, optional boolean NOT NULL, default_features boolean NOT NULL,
            features text[] NOT NULL, target text, kind integer NOT NULL, explicit_name text
        );
        CREATE INDEX dependencies_version_id ON crates_io.dependencies (version_id);
        CREATE TABLE crates_io.version_downloads (
            version_id integer NOT NULL, downloads integer NOT NULL, date date NOT NULL,
            PRIMARY KEY (version_id, date)
        );
        CREATE TABLE crates_io.dump_import (
            singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
            snapshot_at timestamptz NOT NULL, imported_at timestamptz NOT NULL, metadata jsonb NOT NULL
        );
        "#,
    )
    .unprepared()
    .await?;
    Ok(())
}
