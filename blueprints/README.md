# Moox Blueprints

Here are blueprints, they contain

- Cargo.toml
- env.example
- README.md
- app.rs - wird benötigt weil SPs m. W. nicht automatisch registriert werden in Laravel Rust, wird dann in /src kopiert
- main.rs?
- lib.rs?

Alternativ zur den rs-Files wäre natürlich auch eine TOML möglich und die rs-files werden von XTASK gebaut ...?

Available Blueprints:

| App | Domain | Port |
|---|---|---:|
| moox | `moox.test` | 8100 |
| laraverse | `laraverse.test` | 8101 |
| datio-central | `central.datio.test` | 8102 |
| datio-api | `api.datio.test` | 8103 |
| datio-web | `datio.test` | 8104 |
| datio-worker | `worker.datio.test | 8105 |
| alf-mx | `alf.test` | 8106 |