<div align="center">

<a href="https://maraca.dev">
  <img src="docs/banner.svg" alt="maraca-registry — Verified source registry server and Elm web UI powering maraca.dev" width="100%" />
</a>

<br />
<br />

[![CI](https://github.com/apenugon/maraca-registry/actions/workflows/ci.yml/badge.svg)](https://github.com/apenugon/maraca-registry/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-2f6f44)](LICENSE)
[![Live Registry](https://img.shields.io/badge/live-maraca.dev-1d3c27)](https://maraca.dev)
[![Backend](https://img.shields.io/badge/backend-Rust%20%2F%20Axum%20%2B%20SQLite-orange)](server/)
[![Frontend](https://img.shields.io/badge/frontend-Elm%200.19.1-1293d8)](web/)
[![GitHub Stars](https://img.shields.io/github/stars/apenugon/maraca-registry?style=social)](https://github.com/apenugon/maraca-registry/stargazers)

[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-apenugon-maraca-registry-1f5f2d81/badge.svg)](https://www.tensorblock.co/mcp/servers/github-apenugon-maraca-registry-1f5f2d81)

<p>
  <strong>The open-source package registry, sandboxed Rattle/AnTT proof verifier, and Elm web UI powering <a href="https://maraca.dev">maraca.dev</a>.</strong>
</p>

<p>
  <a href="https://maraca.dev">Live Site</a> &nbsp;&middot;&nbsp;
  <a href="https://github.com/apenugon/maraca">maraca CLI</a> &nbsp;&middot;&nbsp;
  <a href="#api-reference">API Reference</a> &nbsp;&middot;&nbsp;
  <a href="#self-hosting">Self-Hosting</a> &nbsp;&middot;&nbsp;
  <a href="https://maraca.dev/llms.txt">llms.txt</a>
</p>

</div>

> [!NOTE]
> **Unofficial & Research Preview.** `maraca-registry` and [maraca.dev](https://maraca.dev) are independent community projects and are not affiliated with, sponsored by, or endorsed by Anthropic. Upstream Rattle and AnTT are unaudited research previews — do not rely on them for production security.

---

<div align="center">
  <a href="https://maraca.dev">
    <img src="docs/maraca-dev-preview.png" alt="maraca.dev web UI screenshot" width="96%" />
  </a>
</div>

---

## Why maraca & maraca.dev?

Rattle proves code correct down to x86-64 Linux machine code, but formal verification only scales across a software ecosystem if dependencies carry **verifiable proof provenance** rather than unverified trust badges:

- **Sandboxed server-side re-verification** — Every uploaded Seed, Program, or AnTT Root is unpacked with its full transitive closure and re-proved via server-side proof checks with a pinned Stage-5 Rattle + AnTT compiler before acceptance (`0 axioms`, `0 holes`, `0 unproved modules`).
- **Verification isolation scope** — The server-side verifier enforces strict tarball sanitization (<= 10 MB compressed / 50 MB uncompressed / 2,000 entries, regular files & dirs only, no symlinks/hardlinks/path traversal), strips all uploaded Bazel build files (`MODULE.bazel`, `BUILD*`, `.bazelrc`, `tools/`), resolves dependencies strictly from the registry's own verified blobs, runs Rattle/AnTT under Bazel's offline action sandbox (`--sandbox_default_allow_network=false`), and caps concurrency (`1`), memory (`4 GiB`), CPUs (`2`), and wall-clock time (`--verify-timeout-secs`). It uses Bazel's local action sandbox rather than a separate VM or rootless container, so untrusted compiler-exploitation threat models are out of scope (matching upstream Rattle's research-preview threat model).
- **`Verified Together ✓` & proof tiers** — Every package page distinguishes `Fully Functionally Verified` (100% of `pub fn`s carrying machine-checked AnTT `requires`/`ensures` contracts), `Partial Functional Proofs`, and `Total & Panic-Free`, and checks whether a package and all transitive deps were verified by the exact same compiler SHA-256.
- **Only formally verified Rattle build system (Bazel is not verified)** — Pairs with the zero-Bazel [`maraca` CLI](https://github.com/apenugon/maraca), whose build-step planner, stale-cache invalidation, workspace DAG waves, `[policy]` evaluator, and contract-weakening diff are formally proved in Rattle + AnTT (`maraca_core` + whole-program-verified x86-64 ELF `maraca_planner`, `0 axioms`, `0 holes`), plus proof-pinned `maraca.lock` (`--locked`, `--frozen`) and `used_functional` call-site auditing.
- **AI-agent & swarm native** — Serves `/llms.txt`, `/skill.md`, `/api/v1/seeds/:name/interface`, Cargo-compatible `/index/...` & RFC 0000 `/rattle-index/` sparse metadata, and a zero-auth hosted Streamable HTTP MCP server at `https://maraca.dev/mcp` (13 tools) alongside the CLI's `maraca mcp` (16 local stdio tools, wired via `maraca mcp install` across 8 clients) and `maraca plan --json`.
- **Open & self-hostable** — Single Rust/Axum + SQLite binary + static Elm 0.19.1 SPA; run your own private verified registry in minutes.

---

## Features

- **Sandboxed server-side proof verification** — Every published Seed, Program, or AnTT Root tarball is unpacked into an isolated sandbox (`verifier-sandbox/`) along with its resolved transitive dependencies and independently re-verified with a pinned Stage-5 Rattle + AnTT compiler before acceptance (with configurable wall-clock timeouts and serialized execution).
- **`Verified Together` dependency graph** — Tracks compiler SHA-256 hashes, axiom counts, proof holes, public-function contract coverage, and transitive dependency verdicts across all published packages.
- **Seeds, Programs, and AnTT Roots** — First-class filtering and browsing for verified libraries (`lib`), source-installable CLI programs (`bin`, via `maraca install`), and standalone AnTT mathematics/proof libraries (`root`).
- **Self-service accounts & scoped API tokens** — Argon2id password hashing, cookie sessions, and revocable per-device bearer tokens (`publish-seeds` scope) manageable at `maraca.dev/#/tokens`.
- **Hardware-tagged performance benchmarks** — Per-package benchmark submissions via `maraca bench --publish` tagged with CPU, architecture, core count, OS, and compiler SHA-256.
- **Cargo-compatible sparse index & agent endpoints** — Standard `/index/...` NDJSON sparse index plus machine-readable `/llms.txt`, `/skill.md`, and `/api/v1/seeds/:name/interface` endpoints for AI coding agents.
- **Type-safe Elm 0.19.1 frontend** — Zero-framework, mobile-responsive single-page web app compiled to static assets (`web/dist/`).

---

## Architecture

```mermaid
flowchart TB
    Client["maraca CLI / Browser / AI Agent"] --> API["Axum HTTP Server (server/)"]
    API --> SPA["Elm 0.19.1 Static SPA (web/dist/)"]
    API --> DB[("SQLite WAL (data/maraca.db)<br/>users · tokens · seeds · versions · toolchains · benchmarks")]
    API --> Blobs[("Content-Addressed Blob Store<br/>data/blobs/seeds/ · data/blobs/toolchains/")]
    API -->|"PUT /api/v1/seeds/publish"| Verifier["Sandboxed ServerVerifier<br/>(rattle + antt + transitive deps)"]
    Verifier -->|"Verified Certificate"| DB
```

### Repository Layout

| Directory | Stack | Purpose |
|---|---|---|
| [`server/`](server/) | Rust (`axum`, `tokio`, `rusqlite`, `argon2`) | Registry REST API, auth/tokens, sparse index, blob streaming, and `ServerVerifier` |
| [`web/`](web/) | Elm 0.19.1 + CSS | Responsive web UI (`Seeds`, `Programs`, `Roots`, `Toolchains`, `Docs`, `Tokens`) |
| [`ops/`](ops/) | Shell / systemd | Production service & operational scripts |

---

## Self-Hosting

### 1. Build the Elm frontend

```sh
cd web
elm make src/Main.elm --optimize --output=dist/elm.js
```

### 2. Build & run the Rust registry server

```sh
cd server
cargo build --release

./target/release/maraca-registry \
  --host 127.0.0.1 \
  --port 8787 \
  --data-dir ../data \
  --web-dir ../web/dist \
  --rattle-dir /path/to/rattle/rattle \
  --verify-timeout-secs 600
```

### CLI Flags

| Flag | Default | Description |
|---|---|---|
| `--host` | `127.0.0.1` | Bind address |
| `--port` | `8787` | Bind port |
| `--data-dir` | `./data` | Root directory for `maraca.db`, `blobs/`, and `verifier-sandbox/` |
| `--web-dir` | `./web/dist` | Directory containing the compiled Elm SPA (`index.html`, `app.js`, assets) |
| `--auth-token` | *(unset)* | Optional static admin bearer token (required for `PUT /api/v1/toolchains/...`) |
| `--rattle-dir` | *(unset)* | Trusted Rattle checkout/toolchain directory; enables sandboxed server-side proof verification |
| `--bazel-bin` | `bazel` | Path to Bazel binary used inside the server verifier sandbox |
| `--verify-timeout-secs` | `120` | Hard wall-clock timeout per publish verification |

---

## Storage Layout

```text
data/
  maraca.db                             # SQLite database (WAL mode)
  blobs/
    seeds/<name>-<version>.tar.gz       # SHA-256 verified package tarballs
    toolchains/rattle-<ver>-<target>.tar.zst
  verifier-sandbox/                     # Isolated server-side verification workspace & cache
```

---

## API Reference

| Method | Path | Description |
|---|---|---|
| `GET` | `/api/v1/health` | Registry health & live counts (seeds, programs, roots, verified, downloads, toolchains) |
| `GET` | `/llms.txt` | Concise registry & CLI summary for LLMs and coding agents |
| `GET` | `/skill.md` | Agent skill guide for discovering, inspecting, and publishing Rattle seeds |
| `POST` | `/api/v1/auth/register` | Create a registry account |
| `POST` | `/api/v1/auth/login` | Sign in and start a session |
| `POST` | `/api/v1/auth/logout` | End the active session |
| `GET` | `/api/v1/me` | Return authenticated user profile |
| `GET` / `POST` | `/api/v1/tokens` | List or create scoped CLI API tokens (`publish-seeds`) |
| `DELETE` | `/api/v1/tokens/:id` | Revoke an API token |
| `GET` | `/api/v1/seeds` | Search & filter packages (`?q=&kind=&verified=&sort=`) |
| `PUT` | `/api/v1/seeds/publish` | Upload a package archive (SHA-256 checked + server-side proof verified; up to 512 MB) |
| `GET` / `DELETE` | `/api/v1/seeds/:name` | Package metadata, versions, reverse deps, and proof certificates (or yank owned seed) |
| `GET` | `/api/v1/seeds/:name/interface` | Extracted public `.rt` signatures, `requires`/`ensures` clauses, and `specs/*.antt` |
| `GET` / `POST` | `/api/v1/seeds/:name/benchmarks` | List or submit hardware-tagged function benchmarks (token required for `POST`) |
| `DELETE` | `/api/v1/seeds/:name/:version` | Yank a specific published version you own |
| `GET` | `/api/v1/seeds/:name/:version/download` | Stream package `.tar.gz` and increment download counter |
| `GET` | `/api/v1/toolchains` | List published toolchain bundles and SHA-256 metadata |
| `PUT` | `/api/v1/toolchains/:version/:target` | Upload a toolchain `.tar.zst` (admin token required; up to 1 GB) |
| `GET` | `/api/v1/toolchains/:version/:target/download` | Stream or redirect to toolchain bundle |
| `GET` | `/index/*rest` | Cargo-compatible sparse index (NDJSON) |

---

## Testing

```sh
cd server
cargo test
```

Integration tests ([`server/tests/api.rs`](server/tests/api.rs)) verify account registration & token auth, seed publishing, SHA-256 mismatch rejection, search/filter/sort, reverse dependencies, download counters, sparse index, benchmarks, and toolchain upload/download.

---

## Related Repositories

- **CLI & native build/prove driver:** [`apenugon/maraca`](https://github.com/apenugon/maraca)
- **Upstream Rattle & AnTT:** [`rattle-foundation/rattle`](https://github.com/rattle-foundation/rattle) · [`anthropics/rattle`](https://github.com/anthropics/rattle)

If `maraca.dev` helps you verify, browse, or self-host Rattle packages, please consider ⭐ starring both [`apenugon/maraca-registry`](https://github.com/apenugon/maraca-registry) and [`apenugon/maraca`](https://github.com/apenugon/maraca)!

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
