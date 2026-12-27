# Moox Test

Generated Laravel Rust application `moox-test` for the first fullstack test run.

- Domain: `moox-test.test`
- Local port: `8107`
- Database: `moox_test`
- Crate: `moox-test`
- Admin package: `moox-test`
- Shell package: `moox-webshell`

Generate copies [`database/seeders`](database/seeders) into the app. After `just migrate moox-test`, seed with `migrate:fresh --seed` in the generated app so the admin Posts and Tags pages have data. The local seeder creates tenant `demo` and Admin `admin@demo.moox-test.test` with password `secret-password`. It refuses to run outside the local environment. Posts and tags are served at `/api/admin/v1/test/` and require that login.

The app loads [`moox-tenancy`](../../crates/moox-tenancy/README.md) in `shared` mode. Shared mode needs the `moox_tenancy` database role from that README.
