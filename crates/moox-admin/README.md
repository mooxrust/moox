# moox-admin

Delivers the admin UI. The browser loads the shared admin components once from this crate.

The package [`moox-admin`](../../packages/moox-admin/package.json) implements the first admin set with React and shadcn/ui. This crate serves that build at `/vendor/moox-admin/`, the overview at `/admin/components` and the admin/web compare page at `/admin/components/compare`. Isolated admin cells are at `/admin/components/preview`.

`?primary=` on the overview writes `--primary` into a theme stylesheet. The same variable is used by the website proof page, so one change updates both sides without rebuilding the component sources.

Every crate with an admin UI uses this delivery. The current `moox-test` shell still hosts the test pages and loads the shared components from this crate.
