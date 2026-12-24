use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Component, Path, PathBuf};

use laravel::time::ToSpan;

use bytes::Bytes;
use flate2::read::MultiGzDecoder;
use futures_util::{SinkExt, StreamExt};
use laravel::config::database::{Host, Source};
use laravel::console::{Console, command};
use laravel::time::Timestamp;
use laravel::{Error, Result, db};
use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc::{self, Receiver, Sender};
use tokio_postgres::Client;
use tokio_postgres_rustls::MakeRustlsConnect;

const TABLES: &[(&str, &str)] = &[
    (
        "categories",
        "category,crates_cnt,created_at,description,id,path,slug",
    ),
    ("crate_downloads", "crate_id,downloads"),
    (
        "crates",
        "created_at,description,documentation,homepage,id,max_features,max_upload_size,name,readme,repository,trustpub_only,updated_at",
    ),
    ("keywords", "crates_cnt,created_at,id,keyword"),
    ("metadata", "total_downloads"),
    ("oauth_github", "account_id,avatar,login,user_id"),
    ("reserved_crate_names", "name"),
    ("reserved_usernames", "username"),
    ("teams", "avatar,github_id,id,login,name,org_id"),
    ("users", "created_at,id,name,username"),
    ("crates_categories", "category_id,crate_id"),
    ("crates_keywords", "crate_id,keyword_id"),
    (
        "crate_owners",
        "crate_id,created_at,created_by,owner_id,owner_kind",
    ),
    (
        "deleted_crates",
        "available_at,created_at,deleted_at,deleted_by,id,message,name",
    ),
    (
        "versions",
        "bin_names,categories,crate_id,crate_size,created_at,description,documentation,downloads,edition,features,has_lib,homepage,id,keywords,license,linecounts,links,num,num_no_build,published_by,repository,rust_version,tar_sha256,trustpub_data,updated_at,yanked,zip_json_sha256,zip_sha256",
    ),
    ("default_versions", "crate_id,num_versions,version_id"),
    (
        "dependencies",
        "crate_id,default_features,explicit_name,features,id,kind,optional,req,target,version_id",
    ),
    ("version_downloads", "date,downloads,version_id"),
];

struct Table {
    name: &'static str,
    columns: String,
    data: Receiver<Bytes>,
}

use laravel::queue::{Queueable, job};

#[derive(Queueable)]
pub struct ImportDump;

#[job(queue = "crates-io", unique_for = 6.hours(), tries = 2, backoff = 10.minutes(), timeout = 2.hours())]
impl ImportDump {
    pub async fn handle(self) -> Result<()> {
        let config = laravel::config();
        let settings = config.section::<crate::Settings>();
        if !settings.enabled || !settings.configured() {
            return Ok(());
        }
        let path = laravel::config()
            .app
            .storage_path("crates-io/db-dump.tar.gz");
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|error| {
                Error::msg(format!("Could not create the dump directory: {error}"))
            })?;
        }
        let response = laravel::http::client::Client::new()
            .user_agent(&settings.agent)
            .timeout(30.minutes())
            .get("https://static.crates.io/db-dump.tar.gz")
            .stream()
            .await?;
        if !response.successful() {
            return Err(Error::msg(format!(
                "Downloading the crates.io dump returned {}",
                response.status()
            )));
        }
        let temporary = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
        let mut file = tokio::fs::File::from_std(temporary.reopen()?);
        let mut chunks = response.chunks();
        while let Some(chunk) = chunks.next().await {
            file.write_all(&chunk?).await?;
        }
        file.flush().await?;
        drop(file);
        temporary.persist(&path).map_err(|error| error.error)?;
        import_archive(&path, None).await
    }
}

/// Import the official dump. Repeatable: dump tables are replaced, older download history stays.
#[command("crates-io:import-dump")]
pub async fn import_dump(
    /// Path to the local db-dump.tar.gz archive.
    archive: PathBuf,
    console: &mut Console,
) -> Result<()> {
    import_archive(&archive, Some(console)).await
}

async fn import_archive(archive: &Path, mut console: Option<&mut Console>) -> Result<()> {
    let file = File::open(archive)
        .map_err(|error| Error::msg(format!("Cannot open {}: {error}", archive.display())))?;
    let mut client = connect().await?;
    let transaction = client.transaction().await.map_err(database_error)?;

    let locked: bool = transaction
        .query_one("SELECT pg_try_advisory_xact_lock(1940317, 1)", &[])
        .await
        .map_err(database_error)?
        .get(0);
    if !locked {
        return Err(Error::msg("A crates.io dump import is already running"));
    }

    transaction
        .batch_execute(
            "CREATE TEMP TABLE snapshot_downloads (LIKE crates_io.version_downloads) ON COMMIT DROP;
             TRUNCATE crates_io.dependencies, crates_io.default_versions, crates_io.versions,
                      crates_io.crate_owners, crates_io.crates_categories, crates_io.crates_keywords,
                      crates_io.crate_downloads, crates_io.crates, crates_io.categories, crates_io.keywords,
                      crates_io.metadata, crates_io.oauth_github, crates_io.reserved_crate_names,
                      crates_io.reserved_usernames, crates_io.teams, crates_io.users, crates_io.deleted_crates,
                       crates_io.dump_import, crates_io.pending_crates;
             DELETE FROM crates_io.sync_state WHERE name IN ('changes', 'index', 'crates', 'versions', 'finalized');",
        )
        .await
        .map_err(database_error)?;

    let (tables, mut incoming) = mpsc::channel(1);
    let reader = tokio::task::spawn_blocking(move || read_archive(file, &tables));
    let mut total_rows = 0;
    while let Some(mut table) = incoming.recv().await {
        let target = if table.name == "version_downloads" {
            "pg_temp.snapshot_downloads".to_owned()
        } else {
            format!("crates_io.{}", table.name)
        };
        // crates.io adds columns to its dump over time. Keep unknown ones as text
        // so a new column never aborts the daily import; the layout check already
        // guaranteed every column we actually read is present.
        let additions = table
            .columns
            .split(',')
            .map(|column| format!("ADD COLUMN IF NOT EXISTS {column} text"))
            .collect::<Vec<_>>()
            .join(", ");
        transaction
            .batch_execute(&format!("ALTER TABLE {target} {additions}"))
            .await
            .map_err(database_error)?;
        let copy = format!(
            "COPY {target} ({}) FROM STDIN WITH (FORMAT CSV)",
            table.columns
        );
        let sink = transaction.copy_in(&copy).await.map_err(database_error)?;
        tokio::pin!(sink);
        while let Some(bytes) = table.data.recv().await {
            sink.as_mut().send(bytes).await.map_err(database_error)?;
        }
        let rows = sink.as_mut().finish().await.map_err(database_error)?;
        total_rows += rows;
        if let Some(console) = console.as_mut() {
            console.info(format!("{}: {rows} rows loaded", table.name));
        }
    }
    let metadata = reader
        .await
        .map_err(|error| Error::msg(format!("Reading the crates.io dump failed: {error}")))??;
    let snapshot = metadata["timestamp"]
        .as_str()
        .ok_or_else(|| Error::msg("The dump metadata has no timestamp"))?;
    snapshot
        .parse::<Timestamp>()
        .map_err(|error| Error::msg(format!("Invalid timestamp in dump metadata: {error}")))?;
    transaction
        .execute(
            "INSERT INTO crates_io.dump_import (snapshot_at, imported_at, metadata)
         VALUES (($1::text)::timestamptz, ($2::text)::timestamptz, ($3::text)::jsonb)",
            &[
                &snapshot,
                &laravel::now().timestamp().to_string(),
                &metadata.to_string(),
            ],
        )
        .await
        .map_err(database_error)?;
    transaction
        .batch_execute(
            "DELETE FROM crates_io.version_downloads
             WHERE date >= (SELECT min(date) FROM snapshot_downloads);
             INSERT INTO crates_io.version_downloads (version_id, downloads, date)
             SELECT version_id, downloads, date FROM snapshot_downloads;
             INSERT INTO crates_io.sync_state (name, through_at)
             SELECT 'download-archive', min(date)::timestamp AT TIME ZONE 'UTC'
             FROM snapshot_downloads
             HAVING min(date) IS NOT NULL
             ON CONFLICT (name) DO NOTHING;
             ANALYZE crates_io.crates, crates_io.versions, crates_io.pending_crates;",
        )
        .await
        .map_err(database_error)?;
    transaction.commit().await.map_err(database_error)?;

    if let Some(console) = console {
        console.success(format!(
            "Imported {total_rows} rows from the crates.io snapshot at {snapshot}."
        ));
    }
    Ok(())
}

async fn connect() -> Result<Client> {
    let connection = db::default_connection()?;
    let settings = connection.configuration();
    let writers = settings
        .write
        .as_ref()
        .map(|endpoint| endpoint.hosts.as_slice());
    let url = match (&settings.source, writers) {
        (_, Some([Host::Url(url)])) => url,
        (Source::Url(url), None) => url,
        _ => {
            return Err(Error::msg(
                "The dump importer needs a PostgreSQL DATABASE_URL or a single DB_WRITE_URL",
            ));
        }
    };
    if settings.password_provider.is_some() {
        return Err(Error::msg(
            "The dump importer needs its database credentials in the PostgreSQL URL",
        ));
    }
    let mut config = url
        .parse::<tokio_postgres::Config>()
        .map_err(|_| Error::msg("The dump importer could not parse the PostgreSQL writer URL"))?;
    let database: String = connection
        .query("SELECT current_database()")
        .use_write_connection()
        .scalar()
        .await?
        .ok_or_else(|| Error::msg("Could not identify the Laravel writer database"))?;
    config.dbname(&database);
    config.connect_timeout(settings.acquire_timeout.into());
    let mut roots = rustls::RootCertStore::empty();
    roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    let tls = rustls::ClientConfig::builder_with_provider(
        rustls::crypto::aws_lc_rs::default_provider().into(),
    )
    .with_safe_default_protocol_versions()
    .map_err(|error| Error::msg(format!("Could not configure PostgreSQL TLS: {error}")))?
    .with_root_certificates(roots)
    .with_no_client_auth();
    let (client, connection) = config
        .connect(MakeRustlsConnect::new(tls))
        .await
        .map_err(database_error)?;
    tokio::spawn(connection);
    Ok(client)
}

/// Validate the dump's CSV header and return the column list to COPY. Every
/// column the importer relies on must be present; crates.io may add further
/// columns, which are imported into auto-created text columns. Column names are
/// restricted to safe identifiers because they are interpolated into SQL.
fn column_list(name: &str, expected: &str, header: &str) -> Result<String> {
    let columns: Vec<&str> = header.split(',').collect();
    if columns.iter().any(|column| !is_safe_identifier(column)) {
        return Err(Error::msg(format!(
            "Unexpected column layout in {name}.csv; no rows were committed"
        )));
    }
    for required in expected.split(',') {
        if !columns.contains(&required) {
            return Err(Error::msg(format!(
                "The {name}.csv dump no longer provides the {required} column; no rows were committed"
            )));
        }
    }
    Ok(columns.join(","))
}

fn is_safe_identifier(column: &str) -> bool {
    let mut characters = column.chars();
    matches!(characters.next(), Some(first) if first == '_' || first.is_ascii_lowercase())
        && characters.all(|character| {
            character == '_' || character.is_ascii_lowercase() || character.is_ascii_digit()
        })
}

fn read_archive(file: File, tables: &Sender<Table>) -> Result<Value> {
    let mut archive = tar::Archive::new(MultiGzDecoder::new(BufReader::new(file)));
    let mut seen = BTreeSet::new();
    let mut root = None;
    let mut metadata = None;
    let mut buffer = vec![0; 256 * 1024];

    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?.into_owned();
        let mut parts = path.components();
        let Some(Component::Normal(directory)) = parts.next() else {
            return Err(Error::msg("Invalid path in the crates.io archive"));
        };
        if root.get_or_insert_with(|| directory.to_owned()) != directory {
            return Err(Error::msg(
                "The crates.io archive must have a single root directory",
            ));
        }
        let path = parts.as_path();
        if path == Path::new("metadata.json") {
            if metadata.is_some()
                || !entry.header().entry_type().is_file()
                || entry.size() > 64 * 1024
            {
                return Err(Error::msg(
                    "Invalid or duplicate metadata.json in the crates.io archive",
                ));
            }
            metadata = Some(serde_json::from_reader(entry).map_err(|error| {
                Error::msg(format!(
                    "Invalid metadata.json in the crates.io archive: {error}"
                ))
            })?);
            continue;
        }
        if !path.starts_with("data") || path.extension().is_none_or(|extension| extension != "csv")
        {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        let &(name, expected) = TABLES
            .iter()
            .find(|(table, _)| *table == name)
            .ok_or_else(|| Error::msg(format!("Unsupported dump table: {}", path.display())))?;
        if path.parent() != Some(Path::new("data"))
            || !entry.header().entry_type().is_file()
            || !seen.insert(name)
        {
            return Err(Error::msg(format!(
                "Invalid or duplicate dump table: {name}"
            )));
        }

        let mut csv = BufReader::new(&mut entry);
        let mut header = String::new();
        csv.by_ref().take(4096).read_line(&mut header)?;
        let columns = column_list(name, expected, header.trim_end())?;
        let (send, data) = mpsc::channel(4);
        tables
            .blocking_send(Table {
                name,
                columns,
                data,
            })
            .map_err(|_| import_stopped())?;
        loop {
            let size = csv.read(&mut buffer)?;
            if size == 0 {
                break;
            }
            send.blocking_send(Bytes::copy_from_slice(&buffer[..size]))
                .map_err(|_| import_stopped())?;
        }
    }

    // Read through the gzip trailer before letting the database commit.
    io::copy(&mut archive.into_inner(), &mut io::sink())?;
    let missing: Vec<_> = TABLES
        .iter()
        .map(|(table, _)| *table)
        .filter(|table| !seen.contains(table))
        .collect();
    if !missing.is_empty() {
        return Err(Error::msg(format!(
            "Missing dump tables: {}",
            missing.join(", ")
        )));
    }
    metadata.ok_or_else(|| Error::msg("Missing metadata.json in the crates.io archive"))
}

fn database_error(error: tokio_postgres::Error) -> Error {
    Error::msg(error.as_db_error().map_or_else(
        || error.to_string(),
        |database| match database.table() {
            Some(table) => format!("PostgreSQL ({table}): {}", database.message()),
            None => format!("PostgreSQL: {}", database.message()),
        },
    ))
}

fn import_stopped() -> Error {
    Error::msg("The crates.io dump import stopped before the archive was fully read")
}

#[cfg(test)]
mod tests {
    use super::column_list;

    const EXPECTED: &str = "bin_names,crate_id,created_at,id,num";

    #[test]
    fn additional_dump_columns_are_accepted_and_kept() {
        let header = "bin_names,crate_id,created_at,id,lib_name,num,yank_message";
        assert_eq!(column_list("versions", EXPECTED, header).unwrap(), header);
    }

    #[test]
    fn a_missing_required_column_is_rejected() {
        let header = "bin_names,crate_id,created_at,num";
        assert!(column_list("versions", EXPECTED, header).is_err());
    }

    #[test]
    fn unsafe_column_names_are_rejected() {
        for header in ["id,crate_id); drop table", "id,Crate_Id", "id,,num"] {
            assert!(column_list("versions", EXPECTED, header).is_err());
        }
    }
}
