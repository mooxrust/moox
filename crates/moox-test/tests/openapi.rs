use std::fs;
use std::path::PathBuf;

#[test]
fn the_committed_openapi_specification_is_current() {
    moox_api::reset();
    moox_api::register(moox_test_crate::definition());
    let current = moox_api::openapi_document();
    let encoded = serde_json::to_string_pretty(&current).expect("encode");
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("openapi.json");
    if std::env::var("MOOX_WRITE_OPENAPI").as_deref() == Ok("1") {
        fs::write(&path, format!("{encoded}\n")).expect("write openapi");
    }
    let committed = fs::read_to_string(&path).expect("openapi.json");
    assert_eq!(committed.trim(), encoded.trim());
}
