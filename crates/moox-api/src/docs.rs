use serde_json::Value;
use utoipa_scalar::Scalar;

const HTML: &str = r#"<!doctype html>
<html>
<head>
    <title>Scalar</title>
    <meta charset="utf-8"/>
    <meta
            name="viewport"
            content="width=device-width, initial-scale=1"/>
</head>
<body>

<script
        id="api-reference"
        type="application/json">
    $spec
</script>
<script src="/api/admin/v1/docs/scalar.js"></script>
</body>
</html>
"#;

const SCRIPT: &str = include_str!("../assets/scalar/standalone.js");

pub const SCRIPT_PATH: &str = "/api/admin/v1/docs/scalar.js";
pub const VERSION: &str = "1.89.0";

pub fn html(document: Value) -> String {
    Scalar::new(document).custom_html(HTML).to_html()
}

pub fn script() -> &'static str {
    SCRIPT
}
