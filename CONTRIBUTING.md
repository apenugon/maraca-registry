# Contributing to maraca-registry

Contributions to both the Rust backend (`server/`) and Elm frontend (`web/`) are welcome!

## Local Setup

```sh
# 1. Run backend tests
cd server
cargo test

# 2. Build the Elm frontend
cd ../web
elm make src/Main.elm --optimize --output=dist/app.js
```

## Guidelines

- Keep the Rust server (`server/`) cleanly tested with `cargo test`.
- Keep the Elm frontend (`web/`) compiling cleanly with `elm make src/Main.elm --optimize`.
- Preserve honest verification status reporting (`Verified Together` vs `Compiled · Unproved`) and security boundaries in `server/src/verifier.rs`.
- All contributions are licensed under the [Apache License, Version 2.0](LICENSE).
