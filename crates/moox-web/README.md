# moox-web

Delivers the web UI. Website pages load Basecoat styles from this crate and render HTML through MiniJinja. The website never loads React because of this work.

The first set is button, input and card. `/site` is the proof page. Isolated web cells are at `/site/preview`. Those pages are available in the local and testing environments. `/site/variables.css` serves the shared variables at request time. `?primary=` overrides `--primary` and `--primary-foreground` without a rebuild.

Routing, themes, multisite, multi-domain and localization stay in later issues.
