# moox-web

Delivers the web UI. Website pages load Basecoat styles from this crate and render HTML through MiniJinja. The website never loads React because of this work.

The first set is button, input and card. `/site` is the proof page. Isolated web cells are at `/site/preview`. `?primary=` overrides `--primary` without a rebuild.

Routing, themes, multisite, multi-domain and localization stay in later issues.
