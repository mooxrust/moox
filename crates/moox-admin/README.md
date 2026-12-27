# moox-admin

Delivers the admin UI. The browser loads the shared admin components once from this crate.

The package [`moox-admin`](../../packages/moox-admin/package.json) implements the first admin set with React and shadcn/ui. This crate serves that build at `/vendor/moox-admin/`, the overview at `/admin/components` and the admin/web compare page at `/admin/components/compare`. Isolated admin cells are at `/admin/components/preview`. Those catalog pages are available in the local and testing environments.

`/admin/components/variables.css` serves the shared variables. In the local workspace it reads [`moox-components`](../moox-components/assets/variables.css) at request time, so a variable change appears without a rebuild. `?primary=` writes `--primary` and a contrasting `--primary-foreground` into `/admin/components/theme.css`. The website uses the same tokens.

Every crate with an admin UI uses this delivery. The current `moox-test` shell still hosts the test pages and loads the shared components from this crate.
