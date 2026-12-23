use laravel::{
    model::{BelongsTo, BelongsToMany, HasMany, model},
    time::{Timestamp, civil::Date},
};
use serde_json::Value;

#[model(table = "packagist.packages")]
pub struct Package {
    pub id: i64,
    pub name: String,
    pub vendor: String,
    pub package_name: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub repository: Option<String>,
    pub url: Option<String>,
    pub language: Option<String>,
    pub abandoned: Option<bool>,
    pub replacement_package: Option<String>,
    pub downloads_total: Option<i64>,
    pub downloads_monthly: Option<i64>,
    pub downloads_daily: Option<i64>,
    pub favers: Option<i64>,
    pub github_stars: Option<i64>,
    pub github_watchers: Option<i64>,
    pub github_forks: Option<i64>,
    pub github_open_issues: Option<i64>,
    pub dependents: Option<i64>,
    pub suggesters: Option<i64>,
    pub source_created_at: Option<Timestamp>,
    pub source_updated_at: Option<Timestamp>,
    pub stable_modified: Option<String>,
    pub dev_modified: Option<String>,
    pub advisory_checked_at: Option<Timestamp>,
    pub fetched_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub data: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub versions: HasMany<Version>,
    #[has_many]
    pub downloads: HasMany<DownloadStatistic>,
    #[has_many]
    pub dependent_packages: HasMany<Dependent>,
    #[has_many(foreign_key = "package_name", local_key = "name")]
    pub advisories: HasMany<SecurityAdvisory>,
    #[belongs_to_many(table = "packagist.package_maintainer")]
    pub maintainers: BelongsToMany<Maintainer>,
}
#[model(table = "packagist.versions")]
pub struct Version {
    pub id: i64,
    pub package_id: i64,
    pub version: String,
    pub version_normalized: Option<String>,
    pub description: Option<String>,
    pub r#type: Option<String>,
    pub homepage: Option<String>,
    pub time: Option<Timestamp>,
    pub published_time: Option<Timestamp>,
    pub default_branch: Option<bool>,
    pub source_type: Option<String>,
    pub source_url: Option<String>,
    pub source_reference: Option<String>,
    pub dist_type: Option<String>,
    pub dist_url: Option<String>,
    pub dist_reference: Option<String>,
    pub dist_shasum: Option<String>,
    pub installation_source: Option<String>,
    pub target_dir: Option<String>,
    pub notification_url: Option<String>,
    pub minimum_stability: Option<String>,
    pub prefer_stable: Option<bool>,
    pub autoload: Option<Value>,
    pub autoload_dev: Option<Value>,
    pub include_path: Option<Value>,
    pub extra: Option<Value>,
    pub bin: Option<Value>,
    pub scripts: Option<Value>,
    pub scripts_descriptions: Option<Value>,
    pub scripts_aliases: Option<Value>,
    pub config: Option<Value>,
    pub archive: Option<Value>,
    pub repositories: Option<Value>,
    pub support: Option<Value>,
    pub funding: Option<Value>,
    pub branch_alias: Option<Value>,
    pub abandoned: Option<bool>,
    pub replacement_package: Option<String>,
    pub development: bool,
    pub fetched_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub data: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub package: BelongsTo<Package>,
    #[has_many]
    pub dependencies: HasMany<Dependency>,
    #[has_many]
    pub authors: HasMany<VersionAuthor>,
    #[has_many]
    pub downloads: HasMany<DownloadStatistic>,
    #[belongs_to_many(table = "packagist.version_keyword")]
    pub keywords: BelongsToMany<Keyword>,
    #[belongs_to_many(table = "packagist.version_license")]
    pub licenses: BelongsToMany<License>,
}
#[model(table = "packagist.dependencies")]
pub struct Dependency {
    pub id: i64,
    pub version_id: i64,
    pub name: String,
    pub requirement: String,
    pub r#type: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub version: BelongsTo<Version>,
}
#[model(table = "packagist.maintainers")]
pub struct Maintainer {
    pub id: i64,
    pub name: String,
    pub avatar_url: Option<String>,
    pub profile_url: Option<String>,
    pub data: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to_many(table = "packagist.package_maintainer")]
    pub packages: BelongsToMany<Package>,
}
#[model(table = "packagist.version_authors")]
pub struct VersionAuthor {
    pub id: i64,
    pub version_id: i64,
    pub position: i64,
    pub name: Option<String>,
    pub email: Option<String>,
    pub homepage: Option<String>,
    pub role: Option<String>,
    pub data: Value,
    #[belongs_to]
    pub version: BelongsTo<Version>,
}
#[model(table = "packagist.keywords")]
pub struct Keyword {
    pub id: i64,
    pub name: String,
    #[belongs_to_many(table = "packagist.version_keyword")]
    pub versions: BelongsToMany<Version>,
}
#[model(table = "packagist.licenses")]
pub struct License {
    pub id: i64,
    pub name: String,
    #[belongs_to_many(table = "packagist.version_license")]
    pub versions: BelongsToMany<Version>,
}
#[model(table = "packagist.download_statistics")]
pub struct DownloadStatistic {
    pub id: i64,
    pub package_id: i64,
    pub version_id: Option<i64>,
    pub downloads_total: Option<i64>,
    pub downloads_monthly: Option<i64>,
    pub downloads_daily: Option<i64>,
    pub statistics_date: Option<Date>,
    pub fetched_at: Timestamp,
    pub data: Value,
    #[belongs_to]
    pub package: BelongsTo<Package>,
    #[belongs_to]
    pub version: BelongsTo<Option<Version>>,
}
#[model(table = "packagist.dependents")]
pub struct Dependent {
    pub id: i64,
    pub package_id: i64,
    pub dependent_package_name: String,
    pub data: Value,
    pub fetched_at: Timestamp,
    #[belongs_to]
    pub package: BelongsTo<Package>,
}
#[model(table = "packagist.security_advisories")]
pub struct SecurityAdvisory {
    pub id: i64,
    pub advisory_id: String,
    pub package_name: String,
    pub title: Option<String>,
    pub link: Option<String>,
    pub cve: Option<String>,
    pub affected_versions: Option<String>,
    pub reported_at: Option<Timestamp>,
    pub composer_repository: Option<String>,
    pub severity: Option<String>,
    pub sources: Option<Value>,
    pub data: Value,
    pub fetched_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
#[model(table = "packagist.statistics")]
pub struct Statistic {
    pub id: i64,
    pub downloads_total: Option<i64>,
    pub data: Value,
    pub fetched_at: Timestamp,
}
