use laravel::db::Transaction;

pub async fn migrate(tx:&mut Transaction<'_>)->laravel::Result<()>{
 tx.query(r#"
DROP SCHEMA IF EXISTS packagist CASCADE;
CREATE SCHEMA packagist;
SET LOCAL search_path TO packagist,public;
CREATE TABLE packages (
 id bigserial PRIMARY KEY, name text NOT NULL UNIQUE, vendor text NOT NULL, package_name text NOT NULL,
 description text, type text, repository text, url text, language text, abandoned boolean, replacement_package text,
 downloads_total bigint, downloads_monthly bigint, downloads_daily bigint, favers bigint,
 github_stars bigint, github_watchers bigint, github_forks bigint, github_open_issues bigint, dependents bigint, suggesters bigint,
 source_created_at timestamptz, source_updated_at timestamptz, fetched_at timestamptz DEFAULT now(), deleted_at timestamptz,
 data jsonb NOT NULL DEFAULT '{}', created_at timestamptz DEFAULT now(), updated_at timestamptz DEFAULT now(),
 stable_modified text, dev_modified text, advisory_checked_at timestamptz
);
CREATE INDEX ON packages(vendor);
CREATE INDEX ON packages(type);
CREATE INDEX ON packages(abandoned);
CREATE INDEX ON packages(downloads_total);
CREATE INDEX ON packages(favers);
CREATE INDEX ON packages(fetched_at);
CREATE TABLE versions (
 id bigserial PRIMARY KEY, package_id bigint NOT NULL REFERENCES packages, version text NOT NULL,
 version_normalized text, description text, type text, homepage text, time timestamptz, published_time timestamptz, default_branch boolean,
 source_type text, source_url text, source_reference text, dist_type text, dist_url text, dist_reference text, dist_shasum text,
 installation_source text, target_dir text, notification_url text, minimum_stability text, prefer_stable boolean,
 autoload jsonb, autoload_dev jsonb, include_path jsonb, extra jsonb, bin jsonb, scripts jsonb, scripts_descriptions jsonb,
 scripts_aliases jsonb, config jsonb, archive jsonb, repositories jsonb, support jsonb, funding jsonb, branch_alias jsonb,
 abandoned boolean, replacement_package text, fetched_at timestamptz DEFAULT now(), deleted_at timestamptz, data jsonb NOT NULL DEFAULT '{}',
 created_at timestamptz DEFAULT now(), updated_at timestamptz DEFAULT now(), development boolean NOT NULL DEFAULT false,
 UNIQUE(package_id,version)
);
CREATE INDEX ON versions(version);
CREATE INDEX ON versions(time);
CREATE TABLE dependencies (
 id bigserial PRIMARY KEY, version_id bigint NOT NULL REFERENCES versions, name text NOT NULL, requirement text NOT NULL, type text NOT NULL,
 created_at timestamptz DEFAULT now(), updated_at timestamptz DEFAULT now(), UNIQUE(version_id,name,type)
);
CREATE INDEX ON dependencies(name);
CREATE TABLE maintainers (
 id bigserial PRIMARY KEY,name text NOT NULL UNIQUE,avatar_url text,profile_url text,data jsonb NOT NULL DEFAULT '{}',
 created_at timestamptz DEFAULT now(), updated_at timestamptz DEFAULT now()
);
CREATE TABLE package_maintainer(package_id bigint REFERENCES packages,maintainer_id bigint REFERENCES maintainers,PRIMARY KEY(package_id,maintainer_id));
CREATE INDEX ON package_maintainer(maintainer_id);
CREATE TABLE version_authors (
 id bigserial PRIMARY KEY, version_id bigint NOT NULL REFERENCES versions, position bigint NOT NULL, name text,email text,homepage text,role text,
 data jsonb NOT NULL DEFAULT '{}', UNIQUE(version_id,position)
);
CREATE TABLE keywords(id bigserial PRIMARY KEY,name text NOT NULL UNIQUE);
CREATE TABLE licenses(id bigserial PRIMARY KEY,name text NOT NULL UNIQUE);
CREATE TABLE version_keyword(version_id bigint REFERENCES versions,keyword_id bigint REFERENCES keywords,PRIMARY KEY(version_id,keyword_id));
CREATE INDEX ON version_keyword(keyword_id);
CREATE TABLE version_license(version_id bigint REFERENCES versions,license_id bigint REFERENCES licenses,PRIMARY KEY(version_id,license_id));
CREATE INDEX ON version_license(license_id);
CREATE TABLE download_statistics (
 id bigserial PRIMARY KEY, package_id bigint NOT NULL REFERENCES packages,version_id bigint REFERENCES versions,
 downloads_total bigint, downloads_monthly bigint, downloads_daily bigint, statistics_date date, fetched_at timestamptz DEFAULT now(),data jsonb NOT NULL DEFAULT '{}'
);
CREATE UNIQUE INDEX ON download_statistics(package_id,coalesce(version_id,0),coalesce(statistics_date,'-infinity'::date));
CREATE INDEX ON download_statistics(version_id);
CREATE TABLE dependents (
 id bigserial PRIMARY KEY,package_id bigint NOT NULL REFERENCES packages,dependent_package_name text NOT NULL,
 data jsonb NOT NULL DEFAULT '{}',fetched_at timestamptz DEFAULT now(),UNIQUE(package_id,dependent_package_name)
);
CREATE INDEX ON dependents(dependent_package_name);
CREATE TABLE security_advisories (
 id bigserial PRIMARY KEY, advisory_id text NOT NULL UNIQUE, package_name text NOT NULL,title text,link text,cve text,affected_versions text,
 reported_at timestamptz,composer_repository text,severity text,sources jsonb,data jsonb NOT NULL DEFAULT '{}',fetched_at timestamptz DEFAULT now(),
 created_at timestamptz DEFAULT now(),updated_at timestamptz DEFAULT now()
);
CREATE INDEX ON security_advisories(package_name);
CREATE INDEX ON security_advisories(cve);
CREATE TABLE statistics(id bigserial PRIMARY KEY,downloads_total bigint,data jsonb NOT NULL,fetched_at timestamptz DEFAULT now());
CREATE TABLE sync_state(name text PRIMARY KEY,cursor bigint NOT NULL,updated_at timestamptz DEFAULT now());
SET LOCAL search_path TO public;
 "#).unprepared().await?;
 Ok(())
}
