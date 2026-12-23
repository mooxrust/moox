use laravel::url;
use laravel::view::Html;

pub async fn show() -> Html {
    let css = url::vendor_asset("moox-jobs", "style.css");
    let js = url::vendor_asset("moox-jobs", "app.js");
    Html::raw(format!(
        "<!DOCTYPE html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>Jobs</title>
<link rel=\"stylesheet\" href=\"{css}\">
</head>
<body>
<div id=\"root\"></div>
<script type=\"module\" src=\"{js}\"></script>
</body>
</html>"
    ))
}
