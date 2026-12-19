# maraca-registry

The crates.io equivalent for **Rattle seeds** and prebuilt **Rattle compiler
toolchains**. A pure-Rust (axum/tokio) HTTP backend with JSON + blob storage —
no OpenSSL, no SQLite, just files.

## Layout

- `server/` — Rust binary crate `maraca-registry` (library + CLI).
- `web/` — Elm single-page web UI (built to `web/dist/`, served at `/`).

## Running

```sh
cd server
cargo run -- --port 8787 --data-dir ./data --web-dir ../web/dist
```

Flags:

| flag | default | purpose |
|---|---|---|
| `--host` | `127.0.0.1` | bind address |
| `--port` | `8787` | bind port |
| `--data-dir` | `./data` | `db.json` + `blobs/` storage root |
| `--web-dir` | `./web/dist` | static SPA served at `/` |
| `--auth-token` | *(unset)* | if set, `PUT` endpoints require `Authorization: Bearer <token>` |

## Storage layout

```
data/
  db.json                                 # atomic temp-file + rename, all metadata
  blobs/seeds/<name>-<version>.tar.gz
  blobs/toolchains/rattle-<version>-<target>.tar.zst
```

## API

| method | path | notes |
|---|---|---|
| GET | `/api/v1/health` | counts of seeds / verified / downloads / toolchains |
| GET | `/api/v1/seeds?q=&verified=&sort=` | search; sort by `downloads`/`updated`/`name` |
| GET | `/api/v1/seeds/{name}` | detail incl. versions + reverse deps (404 if missing) |
| GET | `/api/v1/seeds/{name}/{version}/download` | streams tarball, bumps counters |
| PUT | `/api/v1/seeds/publish` | JSON body, base64 tarball, SHA-256 verified (400 on mismatch) |
| GET | `/index/{...}/{name}` | Cargo-compatible sparse index (NDJSON) |
| GET | `/api/v1/toolchains` | list releases |
| PUT | `/api/v1/toolchains/{version}/{target}` | raw `.tar.zst` body + `X-Rattle-Sha256`, `X-Antt-Sha256`, optional `X-Archive-Sha256` |
| GET | `/api/v1/toolchains/{version}/{target}/download` | streams archive, bumps counter |

CORS is permissive for local dev; body limit is 512 MB for large toolchains.

## Tests

```sh
cd server
cargo test
```

Integration tests (`tests/api.rs`) cover publish, SHA-256 mismatch rejection,
search + verified filter, detail + reverse deps, download counter increment,
sparse index, toolchain upload/download, and auth gating.
## License

Licensed under the [Apache License, Version 2.0](LICENSE).
