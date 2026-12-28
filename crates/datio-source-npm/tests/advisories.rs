use datio_source_npm::{NpmProvider, jobs::FetchAdvisories};
use laravel::{http::client, testing::prelude::*};
use std::io::{Cursor, Write};

fn create() -> Application {
    let directory = tempfile::tempdir().unwrap();
    let app = Application::configure()
        .for_testing(directory.path())
        .with_providers(|providers| {
            providers.add(datio_source_repositories::RepositoriesProvider);
            providers.add(NpmProvider);
        })
        .with_envs([
            ("NPM_ENABLED", "true"),
            ("CACHE_STORE", "memory"),
            ("QUEUE_CONNECTION", "sync"),
        ])
        .create();
    app.swap(directory);
    app
}

#[laravel::test(app=create)]
async fn only_complete_downloads_replace_the_daily_archive(
    app: Application,
) -> laravel::Result<()> {
    app.freeze_time();
    let path = laravel::config().app.storage_path(format!(
        "npm/osv/{}.zip",
        laravel::now().timestamp().strftime("%Y-%m-%d")
    ));
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("example.json", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(br#"{"id":"example"}"#)?;
    let bytes = zip.finish().unwrap().into_inner();
    let http = client::fake()
        .prevent_stray_requests()
        .with("*/npm/all.zip", client::response().body(bytes.clone()));
    app.job(FetchAdvisories).await.assert_succeeded();
    assert_eq!(std::fs::read(&path)?, bytes);
    drop(http);
    let _failed = client::fake()
        .prevent_stray_requests()
        .with("*/npm/all.zip", client::response().body("truncated"));
    app.job(FetchAdvisories).await.assert_failed();
    assert_eq!(std::fs::read(&path)?, bytes);
    assert_eq!(std::fs::read_dir(path.parent().unwrap())?.count(), 1);
    Ok(())
}
