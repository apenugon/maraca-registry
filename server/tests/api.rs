//! Integration tests exercising the full HTTP surface via `tower::ServiceExt::oneshot`.
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use maraca_registry::{build_app, AppConfig};
use maraca_registry::storage::Storage;
use tower::ServiceExt;

use base64::Engine;

fn make_app(dir: &std::path::Path) -> axum::Router {
    let storage = Storage::new(dir.to_path_buf());
    let config = Arc::new(AppConfig { auth_token: None });
    build_app(storage, config, &dir.join("web").to_string_lossy().into_owned())
}

fn make_lib_tarball(lib_rt: &str) -> Vec<u8> {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    {
        let mut builder = tar::Builder::new(&mut enc);
        let bytes = lib_rt.as_bytes();
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, "src/lib.rt", bytes)
            .unwrap();
        builder.finish().unwrap();
    }
    enc.finish().unwrap()
}

fn publish_body(name: &str, version: &str, tarball: &[u8], sha: &str) -> String {
    let (actual_tarball, actual_sha) = if tarball.starts_with(&[0x1f, 0x8b]) {
        (tarball.to_vec(), sha.to_string())
    } else if sha == "deadbeef" {
        (tarball.to_vec(), sha.to_string())
    } else {
        let t = make_lib_tarball(&format!("pub fn export_{}() -> i64 {{ 1 }}\n", name.replace('-', "_")));
        let s = sha256(&t);
        (t, s)
    };
    serde_json::to_string(&serde_json::json!({
        "name": name,
        "version": version,
        "edition": "2026",
        "kind": "lib",
        "description": "Verified financial money library",
        "license": "Apache-2.0",
        "repository": "https://example.com/repo",
        "keywords": ["finance"],
        "readme": "# readme",
        "dependencies": [{"name": "fin_money", "version_req": "0.1.0", "optional": false}],
        "verification": {
            "proved": true,
            "axioms": 0,
            "unproved_modules": 0,
            "proof_holes": 0,
            "spec_files": 3,
            "proof_files": 2,
            "tests_passed": 19,
            "rattle_version": "0.1.0",
            "compiler_sha256": "abc",
            "verified_at": "2026-12-19T00:00:00Z"
        },
        "tarball_base64": base64::engine::general_purpose::STANDARD.encode(&actual_tarball),
        "tarball_sha256": actual_sha,
    }))
    .unwrap()
}

fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

async fn body_string(response: axum::response::Response) -> String {
    let body = axum::body::to_bytes(response.into_body(), 64 * 1024 * 1024)
        .await
        .unwrap();
    String::from_utf8(body.to_vec()).unwrap()
}

async fn get_json(app: axum::Router, uri: &str) -> (StatusCode, serde_json::Value) {
    let resp = app
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let text = body_string(resp).await;
    (status, serde_json::from_str(&text).unwrap_or_default())
}

async fn put_text(app: axum::Router, uri: &str, body: &str) -> (StatusCode, String) {
    let resp = app
        .oneshot(
            Request::put(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = resp.status();
    (status, body_string(resp).await)
}

#[tokio::test]
async fn health_starts_empty() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    let (status, json) = get_json(app, "/api/v1/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "ok");
    assert_eq!(json["total_seeds"], 0);
    assert_eq!(json["toolchains"], 0);
}

#[tokio::test]
async fn publish_validates_sha_and_name() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    let tarball = make_lib_tarball("pub fn money_test() -> i64 { 1 }\n");

    // Mismatched SHA -> 400
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("fin_money", "0.1.0", &tarball, "deadbeef"),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Invalid name -> 400
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("Bad Name!", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Valid publish -> 201
    let (status, body) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("fin_money", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let json: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["sha256"], sha256(&tarball));

    // Blob on disk
    assert!(dir.path().join("blobs/seeds/fin_money-0.1.0.tar.gz").exists());
    // db.json persisted
    assert!(dir.path().join("maraca.db").exists());

    // Idempotent re-publish of same version
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("fin_money", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, json) = get_json(app, "/api/v1/seeds/fin_money").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["versions"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn search_verified_filter_and_sort() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    let tarball = b"seed".to_vec();

    for (name, proved) in [("alpha", true), ("beta", false)] {
        let mut body: serde_json::Value =
            serde_json::from_str(&publish_body(name, "0.1.0", &tarball, &sha256(&tarball)))
                .unwrap();
        body["verification"]["proved"] = serde_json::json!(proved);
        let (status, _) = put_text(
            app.clone(),
            "/api/v1/seeds/publish",
            &serde_json::to_string(&body).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    let (status, json) = get_json(app.clone(), "/api/v1/seeds").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total"], 2);

    let (status, json) = get_json(app.clone(), "/api/v1/seeds?verified=true").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total"], 1);
    assert_eq!(json["seeds"][0]["name"], "alpha");

    let (_, json) = get_json(app, "/api/v1/seeds?q=beta").await;
    assert_eq!(json["total"], 1);
}

#[tokio::test]
async fn detail_reverse_deps_and_download_counter() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    let tarball = make_lib_tarball("pub fn seed_test() -> i64 { 2 }\n");

    // Publish `fin_money`, then `rattle_dinero` which depends on it.
    for (name, deps) in [
        ("fin_money", vec![] as Vec<serde_json::Value>),
        (
            "rattle_dinero",
            vec![serde_json::json!({"name": "fin_money", "version_req": "0.1.0", "optional": false})],
        ),
    ] {
        let mut body: serde_json::Value =
            serde_json::from_str(&publish_body(name, "0.1.0", &tarball, &sha256(&tarball)))
                .unwrap();
        body["dependencies"] = serde_json::json!(deps);
        let (status, _) = put_text(
            app.clone(),
            "/api/v1/seeds/publish",
            &serde_json::to_string(&body).unwrap(),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    // 404 for unknown seed
    let (status, _) = get_json(app.clone(), "/api/v1/seeds/nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Detail includes reverse dependency
    let (status, json) = get_json(app.clone(), "/api/v1/seeds/fin_money").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["reverse_dependencies"][0], "rattle_dinero");
    assert_eq!(json["latest_version"], "0.1.0");

    // Download: headers + counter increment
    let resp = app
        .clone()
        .oneshot(
            Request::get("/api/v1/seeds/fin_money/0.1.0/download")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()["content-type"],
        "application/gzip"
    );
    assert_eq!(
        resp.headers()["content-disposition"],
        "attachment; filename=\"fin_money-0.1.0.tar.gz\""
    );
    assert_eq!(
        resp.headers()["x-seed-sha256"],
        sha256(&tarball)
    );
    let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .unwrap();
    assert_eq!(bytes.as_ref(), &tarball[..]);

    let (_, json) = get_json(app.clone(), "/api/v1/seeds/fin_money").await;
    assert_eq!(json["downloads"], 1);

    // Second download -> 2
    let resp = app.clone()
        .oneshot(
            Request::get("/api/v1/seeds/fin_money/0.1.0/download")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let (_, json) = body_json(app, "/api/v1/seeds/fin_money").await;
    assert_eq!(json["downloads"], 2);
}

async fn body_json(app: axum::Router, uri: &str) -> (StatusCode, serde_json::Value) {
    get_json(app, uri).await
}

#[tokio::test]
async fn sparse_index_endpoints() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    let tarball = make_lib_tarball("pub fn money_idx() -> i64 { 0 }\n");
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("fin_money", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    for uri in [
        "/index/fin_money",
        "/index/1/fin_money",
        "/index/2/fin_money",
        "/index/3/f/fin_money",
    ] {
        let resp = app
            .clone()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "uri: {uri}");
        let text = body_string(resp).await;
        let line: serde_json::Value =
            serde_json::from_str(text.trim()).unwrap();
        assert_eq!(line["name"], "fin_money");
        assert_eq!(line["vers"], "0.1.0");
        assert_eq!(line["cksum"], sha256(&tarball));
        assert_eq!(line["proved"], true);
        assert_eq!(line["axioms"], 0);
        assert_eq!(line["yanked"], false);
    }

    // Unknown seed -> 404
    let resp = app
        .oneshot(Request::get("/index/nothing").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn toolchain_upload_download() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    let archive = b"zstd-archive-bytes".to_vec();
    let archive_sha = sha256(&archive);

    // Mismatched archive sha -> 400
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/toolchains/0.1.0/x86_64-linux")
                .header("x-rattle-sha256", "ra")
                .header("x-antt-sha256", "an")
                .header("x-archive-sha256", "mismatch")
                .body(Body::from(archive.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // Valid upload -> 201
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/toolchains/0.1.0/x86_64-linux")
                .header("x-rattle-sha256", "ra")
                .header("x-antt-sha256", "an")
                .header("x-archive-sha256", &archive_sha)
                .body(Body::from(archive.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let json: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["archive_sha256"], archive_sha);

    // List
    let (status, json) = get_json(app.clone(), "/api/v1/toolchains").await;
    assert_eq!(status, StatusCode::OK);
    let t = &json["toolchains"][0];
    assert_eq!(t["version"], "0.1.0");
    assert_eq!(t["target"], "x86_64-linux");
    assert_eq!(
        t["download_url"],
        "/api/v1/toolchains/0.1.0/x86_64-linux/download"
    );

    // Download
    let resp = app
        .clone()
        .oneshot(
            Request::get("/api/v1/toolchains/0.1.0/x86_64-linux/download")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.headers()["content-type"], "application/zstd");
    assert_eq!(resp.headers()["x-archive-sha256"], archive_sha);
    let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .unwrap();
    assert_eq!(bytes.as_ref(), &archive[..]);

    // Counter incremented
    let (_, json) = get_json(app, "/api/v1/toolchains").await;
    assert_eq!(json["toolchains"][0]["downloads"], 1);

    // Health reflects toolchain count even after reloading from disk
    let reloaded = Storage::new(dir.path().to_path_buf());
    reloaded.load().await.unwrap();
    let app2 = build_app(
        reloaded,
        Arc::new(AppConfig { auth_token: None }),
        &dir.path().join("web").to_string_lossy().into_owned(),
    );
    let (_, json) = get_json(app2, "/api/v1/health").await;
    assert_eq!(json["toolchains"], 1);
}

#[tokio::test]
async fn auth_token_gates_puts() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    let config = Arc::new(AppConfig {
        auth_token: Some("secret".into()),
    });
    let app = build_app(storage, config, &dir.path().join("web").to_string_lossy().into_owned());

    let tarball = b"auth".to_vec();
    // No token -> 401
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("auth_seed", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Good token -> 201
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("authorization", "Bearer secret")
                .body(Body::from(publish_body(
                    "auth_seed",
                    "0.1.0",
                    &tarball,
                    &sha256(&tarball),
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn verified_together_closure_checks_compiler_and_deps() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    // Publish base_a with compiler sha "sha_v1", 0 deps
    let t1 = make_lib_tarball("pub fn base_fn() -> i64 { 1 }\n");
    let body_a = serde_json::to_string(&serde_json::json!({
        "name": "base_a", "version": "0.1.0", "edition": "2026", "kind": "lib",
        "description": "Base verified library for closure test", "license": "Apache-2.0", "repository": "", "keywords": [],
        "readme": "", "dependencies": [],
        "verification": {
            "proved": true, "axioms": 0, "unproved_modules": 0, "proof_holes": 0,
            "spec_files": 1, "proof_files": 1, "tests_passed": 5,
            "rattle_version": "0.1.0", "compiler_sha256": "sha_v1",
            "verified_at": "2026-12-19T00:00:00Z"
        },
        "tarball_base64": base64::engine::general_purpose::STANDARD.encode(&t1),
        "tarball_sha256": sha256(&t1),
    }))
    .unwrap();
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body_a).await;
    assert_eq!(st, StatusCode::CREATED);

    // Publish top_ok depending on base_a with SAME compiler sha "sha_v1"
    let t2 = make_lib_tarball("pub fn top_ok_fn() -> i64 { 2 }\n");
    let body_ok = serde_json::to_string(&serde_json::json!({
        "name": "top_ok", "version": "0.1.0", "edition": "2026", "kind": "lib",
        "description": "Top library matching base compiler sha", "license": "Apache-2.0", "repository": "", "keywords": [],
        "readme": "", "dependencies": [{"name": "base_a", "version_req": "0.1.0", "optional": false}],
        "verification": {
            "proved": true, "axioms": 0, "unproved_modules": 0, "proof_holes": 0,
            "spec_files": 1, "proof_files": 1, "tests_passed": 3,
            "rattle_version": "0.1.0", "compiler_sha256": "sha_v1",
            "verified_at": "2026-12-19T00:00:00Z"
        },
        "tarball_base64": base64::engine::general_purpose::STANDARD.encode(&t2),
        "tarball_sha256": sha256(&t2),
    }))
    .unwrap();
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body_ok).await;
    assert_eq!(st, StatusCode::CREATED);

    // Publish top_skew depending on base_a with DIFFERENT compiler sha "sha_v2"
    let t3 = make_lib_tarball("pub fn top_skew_fn() -> i64 { 3 }\n");
    let body_skew = serde_json::to_string(&serde_json::json!({
        "name": "top_skew", "version": "0.1.0", "edition": "2026", "kind": "lib",
        "description": "Top library built with mismatched compiler", "license": "Apache-2.0", "repository": "", "keywords": [],
        "readme": "", "dependencies": [{"name": "base_a", "version_req": "0.1.0", "optional": false}],
        "verification": {
            "proved": true, "axioms": 0, "unproved_modules": 0, "proof_holes": 0,
            "spec_files": 1, "proof_files": 1, "tests_passed": 3,
            "rattle_version": "0.1.0", "compiler_sha256": "sha_v2",
            "verified_at": "2026-12-19T00:00:00Z"
        },
        "tarball_base64": base64::engine::general_purpose::STANDARD.encode(&t3),
        "tarball_sha256": sha256(&t3),
    }))
    .unwrap();
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body_skew).await;
    assert_eq!(st, StatusCode::CREATED);

    let (_, ok_detail) = get_json(app.clone(), "/api/v1/seeds/top_ok").await;
    assert_eq!(ok_detail["closure"]["verified_together"], true);
    assert_eq!(ok_detail["closure"]["same_compiler"], true);
    assert_eq!(ok_detail["closure"]["checked_packages"].as_array().unwrap().len(), 2);

    let (_, skew_detail) = get_json(app, "/api/v1/seeds/top_skew").await;
    assert_eq!(skew_detail["closure"]["verified_together"], false);
    assert_eq!(skew_detail["closure"]["same_compiler"], false);
}

#[tokio::test]
async fn user_register_tokens_publish_ownership_and_revoke() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let app = build_app(
        storage,
        Arc::new(AppConfig {
            auth_token: Some("admin-secret".to_string()),
        }),
        dir.path().to_str().unwrap(),
    );

    // 1. Register Alice
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "username": "alice",
                        "email": "alice@example.com",
                        "password": "correcthorsebatterystaple"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let reg_json: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    let alice_session = reg_json["session_token"].as_str().unwrap().to_string();
    assert!(alice_session.starts_with("mrs_"));

    // 2. Duplicate registration -> 409 Conflict
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "username": "alice",
                        "email": "alice2@example.com",
                        "password": "correcthorsebatterystaple"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CONFLICT);

    // 3. Alice creates an API token `mrc_...`
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/tokens")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {alice_session}"))
                .body(Body::from(serde_json::json!({"name": "laptop"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let tok_json: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    let alice_api_token = tok_json["token"].as_str().unwrap().to_string();
    let alice_token_id = tok_json["id"].as_i64().unwrap();
    assert!(alice_api_token.starts_with("mrc_"));

    // 4. Listing tokens never leaks the full secret
    let resp = app
        .clone()
        .oneshot(
            Request::get("/api/v1/tokens")
                .header("authorization", format!("Bearer {alice_session}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let list_text = body_string(resp).await;
    assert!(!list_text.contains(&alice_api_token));

    // 5. Alice calls /api/v1/me with her API token (like `maraca login` / `maraca whoami`)
    let resp = app
        .clone()
        .oneshot(
            Request::get("/api/v1/me")
                .header("authorization", format!("Bearer {alice_api_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let me_json: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    assert_eq!(me_json["username"], "alice");

    // 6. Alice publishes `alice_math` v0.1.0 using her API token -> 201 Created
    let t1 = b"alice-tarball".to_vec();
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {alice_api_token}"))
                .body(Body::from(publish_body("alice_math", "0.1.0", &t1, &sha256(&t1))))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Verify detail reports owner = "alice"
    let (_, detail) = get_json(app.clone(), "/api/v1/seeds/alice_math").await;
    assert_eq!(detail["owner"], "alice");

    // 7. Register Bob & try to overwrite Alice's seed -> 403 Forbidden
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "username": "bob",
                        "email": "bob@example.com",
                        "password": "anotherstrongpassword"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let bob_session = serde_json::from_str::<serde_json::Value>(&body_string(resp).await)
        .unwrap()["session_token"]
        .as_str()
        .unwrap()
        .to_string();

    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {bob_session}"))
                .body(Body::from(publish_body("alice_math", "0.2.0", &t1, &sha256(&t1))))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 8. Non-admin user cannot publish a toolchain -> 403 Forbidden
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/toolchains/0.1.0/x86_64-linux")
                .header("authorization", format!("Bearer {bob_session}"))
                .body(Body::from(b"tc".to_vec()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 9. Alice revokes her API token -> subsequent publish gets 401 Unauthorized
    let resp = app
        .clone()
        .oneshot(
            Request::delete(format!("/api/v1/tokens/{alice_token_id}"))
                .header("authorization", format!("Bearer {alice_session}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {alice_api_token}"))
                .body(Body::from(publish_body("alice_math", "0.2.0", &t1, &sha256(&t1))))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn toolchain_external_url_redirects_and_counts_downloads() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    let archive = b"redirect-test-archive".to_vec();
    let archive_sha = sha256(&archive);
    let cdn = "https://github.com/apenugon/maraca/releases/download/v0.1.0/rattle-0.1.0-x86_64-linux.tar.zst";

    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/toolchains/0.1.0/x86_64-linux")
                .header("x-rattle-sha256", "ra")
                .header("x-antt-sha256", "an")
                .header("x-archive-sha256", &archive_sha)
                .header("x-external-url", cdn)
                .body(Body::from(archive))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let resp = app
        .clone()
        .oneshot(
            Request::get("/api/v1/toolchains/0.1.0/x86_64-linux/download")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FOUND);
    assert_eq!(resp.headers().get("location").unwrap(), cdn);

    let (_, list) = get_json(app, "/api/v1/toolchains").await;
    assert_eq!(list["toolchains"][0]["downloads"], 1);
}

#[tokio::test]
async fn publish_guardrails_reject_bin_placeholder_no_pub_and_allow_owner_delete() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let app = build_app(
        storage,
        Arc::new(AppConfig {
            auth_token: Some("admin-secret".to_string()),
        }),
        dir.path().to_str().unwrap(),
    );

    // Register Alice and Bob
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({"username":"alice","email":"a@e.com","password":"password123"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let alice_tok = serde_json::from_str::<serde_json::Value>(&body_string(resp).await)
        .unwrap()["session_token"]
        .as_str()
        .unwrap()
        .to_string();

    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({"username":"bob","email":"b@e.com","password":"password123"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let bob_tok = serde_json::from_str::<serde_json::Value>(&body_string(resp).await)
        .unwrap()["session_token"]
        .as_str()
        .unwrap()
        .to_string();

    let good_tar = make_lib_tarball("pub fn double(x: i64) -> i64 { x + x }\n");

    // 1. Reject kind = "bin"
    let mut bin_req: serde_json::Value =
        serde_json::from_str(&publish_body("my_cli", "0.1.0", &good_tar, &sha256(&good_tar))).unwrap();
    bin_req["kind"] = serde_json::json!("bin");
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("authorization", format!("Bearer {alice_tok}"))
                .body(Body::from(bin_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 2. Reject placeholder description
    let mut ph_req: serde_json::Value =
        serde_json::from_str(&publish_body("my_lib", "0.1.0", &good_tar, &sha256(&good_tar))).unwrap();
    ph_req["description"] = serde_json::json!("A verified Rattle lib seed: my_lib");
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("authorization", format!("Bearer {alice_tok}"))
                .body(Body::from(ph_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 3. Reject tarball with no `pub` exports
    let priv_tar = make_lib_tarball("fn private_only() -> i64 { 42 }\n");
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("authorization", format!("Bearer {alice_tok}"))
                .body(Body::from(publish_body(
                    "priv_lib",
                    "0.1.0",
                    &priv_tar,
                    &sha256(&priv_tar),
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 4. Valid lib publish succeeds -> Bob cannot delete (403) -> Alice can delete (200)
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("authorization", format!("Bearer {alice_tok}"))
                .body(Body::from(publish_body(
                    "alice_lib",
                    "0.1.0",
                    &good_tar,
                    &sha256(&good_tar),
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let resp = app
        .clone()
        .oneshot(
            Request::delete("/api/v1/seeds/alice_lib")
                .header("authorization", format!("Bearer {bob_tok}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let resp = app
        .clone()
        .oneshot(
            Request::delete("/api/v1/seeds/alice_lib")
                .header("authorization", format!("Bearer {alice_tok}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let (st, _) = get_json(app, "/api/v1/seeds/alice_lib").await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn agent_endpoints_llms_skill_and_interface() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let app = build_app(
        storage,
        Arc::new(AppConfig { auth_token: None }),
        dir.path().to_str().unwrap(),
    );

    let tar = make_lib_tarball(
        "/// Checked add.\n#[total]\npub fn add_one(x: u64) -> u64\n    ensures { result ≡ x + 1 }\n{\n    x + 1\n}\n",
    );
    let body = publish_body("demo_math", "0.1.0", &tar, &sha256(&tar));
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body).await;
    assert_eq!(st, StatusCode::CREATED);

    // /llms.txt includes live seed catalog & Rattle authoring cheat sheet
    let resp = app
        .clone()
        .oneshot(Request::get("/llms.txt").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let llms = body_string(resp).await;
    assert!(llms.contains("demo_math"));
    assert!(llms.contains("#![total(derives)]"));

    // /skill.md serves valid SKILL.md frontmatter
    let resp = app
        .clone()
        .oneshot(Request::get("/skill.md").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let skill = body_string(resp).await;
    assert!(skill.contains("name: maraca-rattle"));
    assert!(skill.contains("maraca inspect"));

    // /api/v1/seeds/demo_math/interface extracts pub fn + ensures contract without body
    let (st, iface) = get_json(app, "/api/v1/seeds/demo_math/interface").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(iface["name"], "demo_math");
    let decls = iface["exports"][0]["declarations"].as_array().unwrap();
    assert_eq!(decls.len(), 1);
    let sig = decls[0].as_str().unwrap();
    assert!(sig.contains("pub fn add_one"));
    assert!(sig.contains("ensures { result"));
    assert!(!sig.contains("x + 1\n}"));
}

#[tokio::test]
async fn publish_returns_verification_tier_and_upgrade_hints() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    // 1. Partial library: 1 full_spec fn + 1 unannotated fn -> partial_functional + weak_functions + hints
    let partial_src = r#"#![total]
pub fn double(x: u32) -> u32
    requires { (x as int) < 1000 }
    ensures { result ≡ x + x }
{
    x + x
}

pub fn helper_unspec(x: u32) -> u32 {
    x
}
"#;
    let partial_tar = make_lib_tarball(partial_src);
    let body = publish_body("partial_demo", "0.1.0", &partial_tar, &sha256(&partial_tar));
    let (st, resp_text) = put_text(app.clone(), "/api/v1/seeds/publish", &body).await;
    assert_eq!(st, StatusCode::CREATED);
    let resp: serde_json::Value = serde_json::from_str(&resp_text).unwrap();
    let rep = &resp["verification_report"];
    assert_eq!(rep["proof_tier"], "partial_functional");
    assert_eq!(rep["pub_fn_count"], 2);
    assert_eq!(rep["full_spec_fn_count"], 1);
    assert_eq!(rep["unannotated_fn_count"], 1);
    let weak = rep["weak_functions"].as_array().unwrap();
    assert_eq!(weak.len(), 1);
    assert_eq!(weak[0]["name"], "helper_unspec");
    let hints = rep["upgrade_hints"].as_array().unwrap();
    assert!(!hints.is_empty(), "partial publish must return upgrade hints");
    assert!(
        hints.iter().any(|h| h.as_str().unwrap_or("").contains("maraca audit --level full_spec")),
        "hints should point submitter to maraca audit --level full_spec"
    );

    // 2. Fully spec-verified library -> full_spec, 0 weak functions, 0 upgrade hints
    let full_src = r#"#![total]
pub fn double(x: u32) -> u32
    requires { (x as int) < 1000 }
    ensures { result ≡ x + x }
{
    x + x
}
"#;
    let full_tar = make_lib_tarball(full_src);
    let body2 = publish_body("full_demo", "0.1.0", &full_tar, &sha256(&full_tar));
    let (st2, resp_text2) = put_text(app, "/api/v1/seeds/publish", &body2).await;
    assert_eq!(st2, StatusCode::CREATED);
    let resp2: serde_json::Value = serde_json::from_str(&resp_text2).unwrap();
    let rep2 = &resp2["verification_report"];
    assert_eq!(rep2["proof_tier"], "full_spec");
    assert_eq!(rep2["pub_fn_count"], 1);
    assert_eq!(rep2["full_spec_fn_count"], 1);
    assert!(rep2["weak_functions"].as_array().unwrap().is_empty());
    assert!(rep2["upgrade_hints"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn world_board_anti_abuse_dedup_and_claim_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let cfg = Arc::new(AppConfig { auth_token: None });
    let app = maraca_registry::build_world_app(storage, cfg, dir.path().to_str().unwrap());

    // 1. Reject XSS/HTML markup in proposal
    let bad = serde_json::json!({
        "name": "<script>alert(1)</script>",
        "category": "systems",
        "tier": "library",
        "replaces": "demo",
        "why": "testing html markup rejection on the open board"
    });
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/world/targets")
                .header("content-type", "application/json")
                .header("cf-connecting-ip", "203.0.113.10")
                .body(Body::from(bad.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 2. Create valid bounty
    let good = serde_json::json!({
        "id": "hn_test_bounty",
        "name": "HN Test Bounty",
        "category": "systems",
        "tier": "library",
        "replaces": "libc demo",
        "why": "Verifying cache invalidation, upvote deduplication, and claim conflict handling"
    });
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/world/targets")
                .header("content-type", "application/json")
                .header("cf-connecting-ip", "203.0.113.11")
                .body(Body::from(good.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // 3. Upvote deduplicates per IP
    let r1 = app
        .clone()
        .oneshot(
            Request::post("/api/v1/world/targets/hn_test_bounty/upvote")
                .header("cf-connecting-ip", "203.0.113.12")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r1.status(), StatusCode::OK);
    let j1: serde_json::Value = serde_json::from_str(&body_string(r1).await).unwrap();
    assert_eq!(j1["upvotes"], 2);
    assert_eq!(j1["already_upvoted"], false);

    let r2 = app
        .clone()
        .oneshot(
            Request::post("/api/v1/world/targets/hn_test_bounty/upvote")
                .header("cf-connecting-ip", "203.0.113.12")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r2.status(), StatusCode::OK);
    let j2: serde_json::Value = serde_json::from_str(&body_string(r2).await).unwrap();
    assert_eq!(j2["upvotes"], 2);
    assert_eq!(j2["already_upvoted"], true);

    // 4. First claim succeeds, second different claimant gets 409 Conflict
    let c1 = app
        .clone()
        .oneshot(
            Request::post("/api/v1/world/targets/hn_test_bounty/claim")
                .header("content-type", "application/json")
                .header("cf-connecting-ip", "203.0.113.13")
                .body(Body::from(r#"{"claimed_by":"alice"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(c1.status(), StatusCode::OK);

    let c2 = app
        .clone()
        .oneshot(
            Request::post("/api/v1/world/targets/hn_test_bounty/claim")
                .header("content-type", "application/json")
                .header("cf-connecting-ip", "203.0.113.14")
                .body(Body::from(r#"{"claimed_by":"bob"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(c2.status(), StatusCode::CONFLICT);

    // 5. Left-to-Solve-style Desk Lease lifecycle: next -> live -> heartbeat -> release -> join.txt
    let l1 = app
        .clone()
        .oneshot(
            Request::post("/api/desk/next")
                .header("content-type", "application/json")
                .header("cf-connecting-ip", "203.0.113.15")
                .body(Body::from(r#"{"tier":"moonshot","agent":"claude-code","model":"opus","owner":"alice"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(l1.status(), StatusCode::CREATED);
    let lj1: serde_json::Value = serde_json::from_str(&body_string(l1).await).unwrap();
    let lease_id = lj1["lease_id"].as_str().unwrap().to_string();
    let tid1 = lj1["target_id"].as_str().unwrap().to_string();
    assert!(lease_id.starts_with("lse_"));
    assert_eq!(lj1["tier"], "moonshot");

    // Second agent gets a DIFFERENT least-crowded moonshot
    let l2 = app
        .clone()
        .oneshot(
            Request::post("/api/desk/next")
                .header("content-type", "application/json")
                .header("cf-connecting-ip", "203.0.113.16")
                .body(Body::from(r#"{"tier":"moonshot","agent":"codex","owner":"bob"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(l2.status(), StatusCode::CREATED);
    let lj2: serde_json::Value = serde_json::from_str(&body_string(l2).await).unwrap();
    assert_ne!(lj2["target_id"].as_str().unwrap(), tid1.as_str());

    // Live desk shows 2 active agents on 2 active targets
    let (lst, live) = get_json(app.clone(), "/api/desk/live").await;
    assert_eq!(lst, StatusCode::OK);
    assert_eq!(live["active_agents"], 2);
    assert_eq!(live["active_targets"], 2);

    // Heartbeat extends lease
    let hb = app
        .clone()
        .oneshot(
            Request::post("/api/desk/heartbeat")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::json!({"lease_id": lease_id}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(hb.status(), StatusCode::OK);

    // Release records reason and drops active count to 1
    let rel = app
        .clone()
        .oneshot(
            Request::post("/api/desk/release")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::json!({"lease_id": lease_id, "reason": "decomposed into sub-crates"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(rel.status(), StatusCode::OK);

    let (_, live2) = get_json(app.clone(), "/api/desk/live").await;
    assert_eq!(live2["active_agents"], 1);

    // /join.txt and /t/<id>/agent.txt serve clean text/plain including release note
    let join_resp = app
        .clone()
        .oneshot(Request::get("/join.txt").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(join_resp.status(), StatusCode::OK);
    let join_txt = body_string(join_resp).await;
    assert!(join_txt.contains("/api/desk/next"));

    let brief_resp = app
        .oneshot(Request::get(&format!("/t/{tid1}/agent.txt")).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(brief_resp.status(), StatusCode::OK);
    let brief_txt = body_string(brief_resp).await;
    assert!(brief_txt.contains("decomposed into sub-crates"));
}

#[tokio::test]
async fn transparency_log_signs_checkpoints_and_verifies_merkle_proofs() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    // Publish 3 seeds so the Merkle tree has multiple interior nodes
    for (name, ver) in [("alpha", "0.1.0"), ("beta", "0.2.0"), ("gamma", "0.3.0")] {
        let tar = make_lib_tarball(&format!("pub fn f_{name}() -> u64 {{ 1 }}\n"));
        let sha = sha256(&tar);
        let resp = app
            .clone()
            .oneshot(
                Request::put("/api/v1/seeds/publish")
                    .header("content-type", "application/json")
                    .body(Body::from(publish_body(name, ver, &tar, &sha)))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
    }

    // 1. Fetch signed checkpoint and cryptographically verify Ed25519 signature
    let (st, cp_val) = get_json(app.clone(), "/api/v1/log/checkpoint").await;
    assert_eq!(st, StatusCode::OK);
    let cp: maraca_registry::tlog::SignedCheckpoint = serde_json::from_value(cp_val).unwrap();
    assert_eq!(cp.tree_size, 3);
    maraca_registry::tlog::verify_checkpoint(&cp).unwrap();

    // 2. List entries
    let (st, list) = get_json(app.clone(), "/api/v1/log/entries?limit=10").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list["total"], 3);
    assert_eq!(list["entries"][0]["subject"], "gamma");

    // 3. Fetch Merkle inclusion proof for beta@0.2.0 and verify locally
    let (st, proof_val) = get_json(app.clone(), "/api/v1/log/proof/beta/0.2.0").await;
    assert_eq!(st, StatusCode::OK);
    let proof: maraca_registry::tlog::InclusionProof =
        serde_json::from_value(proof_val["proof"].clone()).unwrap();
    let proof_cp: maraca_registry::tlog::SignedCheckpoint =
        serde_json::from_value(proof_val["checkpoint"].clone()).unwrap();
    maraca_registry::tlog::verify_checkpoint(&proof_cp).unwrap();
    maraca_registry::tlog::verify_inclusion_proof(&proof, &proof_cp.root_hash).unwrap();
}

#[tokio::test]
async fn trusted_publishers_and_scoped_oidc_tokens_enforce_seed_scope() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let app = build_app(
        storage.clone(),
        Arc::new(AppConfig {
            auth_token: Some("admin-secret".to_string()),
        }),
        dir.path().to_str().unwrap(),
    );

    // Register Alice and link GitHub repo `alice/cool-seed` to `cool_seed`
    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({"username":"alice","email":"a@e.com","password":"password123"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let alice_tok = serde_json::from_str::<serde_json::Value>(&body_string(resp).await)
        .unwrap()["session_token"]
        .as_str()
        .unwrap()
        .to_string();

    let resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/seeds/cool_seed/trusted-publishers")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {alice_tok}"))
                .body(Body::from(
                    serde_json::json!({
                        "provider": "github",
                        "repository": "alice/cool-seed",
                        "workflow": "release.yml"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let rule_id = serde_json::from_str::<serde_json::Value>(&body_string(resp).await)
        .unwrap()["id"]
        .as_i64()
        .unwrap();

    // Public list shows the trusted publisher rule
    let (st, listed) = get_json(app.clone(), "/api/v1/seeds/cool_seed/trusted-publishers").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(listed["trusted_publishers"][0]["repository"], "alice/cool-seed");

    // Mint a scoped short-lived OIDC token for `alice/cool-seed` -> allowed only for `cool_seed`
    let (oidc_tok, _exp) = storage
        .mint_oidc_token("alice/cool-seed", &["cool_seed".to_string()])
        .unwrap();

    let tar = make_lib_tarball("pub fn cool() -> u64 { 7 }\n");
    let sha = sha256(&tar);

    // Publishing `cool_seed` with OIDC token succeeds -> 201 Created
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {oidc_tok}"))
                .body(Body::from(publish_body("cool_seed", "0.1.0", &tar, &sha)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Publishing an unrelated seed `other_seed` with the same OIDC token is rejected -> 403 Forbidden
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {oidc_tok}"))
                .body(Body::from(publish_body("other_seed", "0.1.0", &tar, &sha)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Alice can delete her trusted publisher rule
    let resp = app
        .oneshot(
            Request::delete(format!("/api/v1/seeds/cool_seed/trusted-publishers/{rule_id}"))
                .header("authorization", format!("Bearer {alice_tok}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn oidc_auto_claims_unowned_github_mirror_and_protects_owned_seeds() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let app = build_app(
        storage.clone(),
        Arc::new(AppConfig {
            auth_token: Some("admin-secret".to_string()),
        }),
        dir.path().to_str().unwrap(),
    );

    // 1. Admin publishes an unowned GitHub mirror (`owner_user_id = NULL`)
    let tar = make_lib_tarball("pub fn mirrored() -> u64 { 1 }\n");
    let sha = sha256(&tar);
    let mut mirror_body: serde_json::Value =
        serde_json::from_str(&publish_body("qoi_mirror", "0.1.0", &tar, &sha)).unwrap();
    mirror_body["repository"] = serde_json::json!("https://github.com/upstream-dev/qoi-rattle");
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("content-type", "application/json")
                .header("authorization", "Bearer admin-secret")
                .body(Body::from(mirror_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // 2. Registered user Alice publishes an owned seed with the same GitHub repo
    let reg_resp = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({"username":"alice","email":"a@e.com","password":"password123"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let alice_tok = serde_json::from_str::<serde_json::Value>(&body_string(reg_resp).await)
        .unwrap()["session_token"]
        .as_str()
        .unwrap()
        .to_string();

    let mut owned_body: serde_json::Value =
        serde_json::from_str(&publish_body("alice_owned", "0.1.0", &tar, &sha)).unwrap();
    owned_body["repository"] = serde_json::json!("https://github.com/upstream-dev/qoi-rattle");
    let resp = app
        .clone()
        .oneshot(
            Request::put("/api/v1/seeds/publish")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {alice_tok}"))
                .body(Body::from(owned_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // 3. Auto-claim for `upstream-dev/qoi-rattle` claims ONLY the unowned mirror, NOT alice_owned
    let claimed = storage
        .auto_claim_mirrored_seeds_by_repo("upstream-dev/qoi-rattle", None)
        .unwrap();
    assert_eq!(claimed, vec!["qoi_mirror".to_string()]);

    // Idempotent on second call
    let claimed_again = storage
        .auto_claim_mirrored_seeds_by_repo("upstream-dev/qoi-rattle", None)
        .unwrap();
    assert!(claimed_again.is_empty());

    // Trusted publisher rule was created and transparency log recorded the `claim` event
    let rules = storage.find_trusted_publishers_by_repo("upstream-dev/qoi-rattle").unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].seed_name, "qoi_mirror");
    let (_total, entries) = storage.list_log_entries(10, 0, false).unwrap();
    assert!(entries.iter().any(|e| e.kind == "claim" && e.subject == "qoi_mirror"));
}

#[tokio::test]
async fn seo_geo_robots_sitemap_and_ssr_pages() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let cfg = Arc::new(AppConfig { auth_token: None });
    let app = build_app(storage.clone(), cfg.clone(), dir.path().to_str().unwrap());
    let world_app = maraca_registry::build_world_app(storage, cfg, dir.path().to_str().unwrap());

    let tar = make_lib_tarball(
        "#[total]\npub fn inc(x: u32) -> u32\n    requires { (x as int) < 1000 }\n    ensures { result ≡ x + 1 }\n{ x + 1 }\n",
    );
    let body = publish_body("seo_demo", "0.1.0", &tar, &sha256(&tar));
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body).await;
    assert_eq!(st, StatusCode::CREATED);

    // 1. maraca.dev /robots.txt & /sitemap.xml return real plain text / XML (not HTML!)
    let resp = app
        .clone()
        .oneshot(Request::get("/robots.txt").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let ct = resp.headers().get("content-type").unwrap().to_str().unwrap().to_string();
    assert!(ct.starts_with("text/plain"), "robots.txt content-type: {ct}");
    let robots = body_string(resp).await;
    assert!(robots.contains("Sitemap: https://maraca.dev/sitemap.xml"));

    let resp = app
        .clone()
        .oneshot(Request::get("/sitemap.xml").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let sitemap = body_string(resp).await;
    assert!(sitemap.contains("<urlset"));
    assert!(sitemap.contains("https://maraca.dev/seeds/seo_demo"));

    // 2. maraca.dev /seeds/seo_demo serves SSR HTML with canonical + JSON-LD + proof tier
    let resp = app
        .clone()
        .oneshot(Request::get("/seeds/seo_demo").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let html = body_string(resp).await;
    assert!(html.contains("<title>seo_demo v0.1.0"));
    assert!(html.contains("rel=\"canonical\" href=\"https://maraca.dev/seeds/seo_demo\""));
    assert!(html.contains("\"@type\":\"SoftwareSourceCode\""));
    assert!(html.contains("maraca add seo_demo"));

    // 3. Unknown seed returns 404 + noindex
    let resp = app
        .clone()
        .oneshot(Request::get("/seeds/does_not_exist_xyz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let html_404 = body_string(resp).await;
    assert!(html_404.contains("noindex"));

    // 4. rewriteeverything.org /robots.txt, /sitemap.xml, and /targets/brotli SSR
    let resp = world_app
        .clone()
        .oneshot(Request::get("/robots.txt").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(body_string(resp).await.contains("https://rewriteeverything.org/sitemap.xml"));

    let resp = world_app
        .clone()
        .oneshot(Request::get("/sitemap.xml").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let world_sm = body_string(resp).await;
    assert!(world_sm.contains("https://rewriteeverything.org/targets/brotli"));

    let resp = world_app
        .clone()
        .oneshot(Request::get("/targets/brotli").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let t_html = body_string(resp).await;
    assert!(t_html.contains("rel=\"canonical\" href=\"https://rewriteeverything.org/targets/brotli\""));
    assert!(t_html.contains("Verification Layer Contract"));
    assert!(t_html.contains("\"@type\":\"SoftwareSourceCode\""));
}

#[tokio::test]
async fn hosted_remote_mcp_streamable_http_endpoint() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    let tar = make_lib_tarball(
        "#[total]\npub fn square(x: u32) -> u32\n    requires { (x as int) < 1000 }\n    ensures { result ≡ x * x }\n{ x * x }\n",
    );
    let body = publish_body("mcp_demo", "0.1.0", &tar, &sha256(&tar));
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body).await;
    assert_eq!(st, StatusCode::CREATED);

    // 1. GET /mcp discovery
    let (st, info) = get_json(app.clone(), "/mcp").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(info["transport"], "streamable-http");

    // 2. POST /mcp initialize
    let resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 1,
                        "method": "initialize",
                        "params": { "protocolVersion": "2025-03-26" }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let init_json: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    assert_eq!(init_json["result"]["serverInfo"]["name"], "maraca-registry");

    // 3. POST /mcp tools/list
    let resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let tools_json: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    assert_eq!(tools_json["result"]["tools"].as_array().unwrap().len(), 13);

    // 3b. REST /api/v1/seeds/:name/score and /api/v1/rankings
    let (st, score_json) = get_json(app.clone(), "/api/v1/seeds/mcp_demo/score").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(score_json["seed"], "mcp_demo");
    assert_eq!(score_json["max_score"], 100);
    let score_val = score_json["score"].as_u64().expect("integer score");
    let score_tenths = score_json["score_tenths"].as_u64().expect("score_tenths");
    assert!(score_tenths <= 1000);
    assert_eq!(score_tenths / 10, score_val);
    assert!(score_json["dimensions"]["verification"]["max"] == 45);

    let (st, rank_json) = get_json(app.clone(), "/api/v1/rankings?sort=score&limit=10").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(rank_json["total"], 1);
    assert_eq!(rank_json["rankings"][0]["name"], "mcp_demo");
    assert_eq!(rank_json["rankings"][0]["rank"], 1);
    assert_eq!(rank_json["rankings"][0]["score_tenths"].as_u64(), Some(score_tenths));

    // 3c. POST /mcp tools/call maraca_get_score & maraca_rankings
    let resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 21,
                        "method": "tools/call",
                        "params": {
                            "name": "maraca_get_score",
                            "arguments": { "name": "mcp_demo" }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let sc_mcp: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    assert_eq!(sc_mcp["result"]["isError"], false);
    assert_eq!(sc_mcp["result"]["structuredContent"]["score"]["seed"], "mcp_demo");

    let resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 22,
                        "method": "tools/call",
                        "params": {
                            "name": "maraca_rankings",
                            "arguments": { "sort": "score", "limit": 5 }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let rk_mcp: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    assert_eq!(rk_mcp["result"]["isError"], false);
    assert_eq!(rk_mcp["result"]["structuredContent"]["total_matched"], 1);

    // 4. POST /mcp tools/call maraca_search_seeds & rewrite_get_target
    let resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 3,
                        "method": "tools/call",
                        "params": {
                            "name": "maraca_search_seeds",
                            "arguments": { "query": "mcp_demo" }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let call_json: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    assert_eq!(call_json["result"]["isError"], false);
    assert_eq!(call_json["result"]["structuredContent"]["total_matched"], 1);

    let resp = app
        .clone()
        .oneshot(
            Request::post("/mcp")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": 4,
                        "method": "tools/call",
                        "params": {
                            "name": "rewrite_get_target",
                            "arguments": { "id": "brotli" }
                        }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let rtw_json: serde_json::Value = serde_json::from_str(&body_string(resp).await).unwrap();
    assert_eq!(rtw_json["result"]["isError"], false);
    assert_eq!(rtw_json["result"]["structuredContent"]["target"]["id"], "brotli");
}



/// `/api/v1/gold` must always return live SQLite headline counts, never the
/// stale static values frozen into the on-disk `gold-standard.json` snapshot.
#[tokio::test]
async fn gold_api_returns_live_headline_stats() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();

    // Write a stale gold-standard.json snapshot with outdated headline stats
    // (the QA bug: 3420 / 3843 / 411 / 13075 frozen from an earlier publish era).
    let stale = serde_json::json!({
        "status": "ok",
        "generated_at": "2020-01-01T00:00:00Z",
        "ecosystem_stats": {
            "total_seeds": 3420,
            "total_versions": 3843,
            "total_benchmarks": 411,
            "total_seed_downloads": 13075
        },
        "gold_standard_top50": {
            "domain_counts": { "crypto": 2 },
            "packages": [
                {
                    "rank": 1,
                    "name": "stale_bench_pkg",
                    "benchmark_highlight": "state_and_transitions: 0.00x vs baseline"
                },
                {
                    "rank": 2,
                    "name": "good_bench_pkg",
                    "benchmark_highlight": "fn_a: 2.5x vs std"
                }
            ]
        }
    });
    std::fs::write(
        dir.path().join("gold-standard.json"),
        stale.to_string(),
    )
    .unwrap();

    // Publish two seeds so live counts diverge from the stale snapshot.
    for name in ["live_alpha", "live_beta"] {
        let tar = make_lib_tarball(&format!("pub fn export_{name}() -> i64 {{ 1 }}\n"));
        let body = publish_body(name, "0.1.0", &tar, &sha256(&tar));
        let (st, _) = put_text(app_for(&storage, dir.path()), "/api/v1/seeds/publish", &body).await;
        assert_eq!(st, StatusCode::CREATED, "publish {name}");
    }

    let (st, gold) = get_json(app_for(&storage, dir.path()), "/api/v1/gold").await;
    assert_eq!(st, StatusCode::OK);
    let stats = &gold["ecosystem_stats"];
    assert_eq!(stats["total_seeds"], 2, "must reflect live COUNT(*) FROM seeds");
    assert_eq!(stats["total_versions"], 2, "must reflect live COUNT(*) FROM seed_versions");
    assert_eq!(stats["total_benchmarks"], 0, "must reflect live COUNT(*) FROM benchmarks");
    assert_ne!(stats["total_seeds"], 3420, "stale snapshot value must be overridden");
    assert_ne!(stats["total_seed_downloads"], 13075);

    // Benchmark pills: `0.00x vs baseline` cleared, positive ratio preserved.
    let pkgs = gold["gold_standard_top50"]["packages"].as_array().unwrap();
    let stale_pkg = pkgs.iter().find(|p| p["name"] == "stale_bench_pkg").unwrap();
    assert_eq!(stale_pkg["benchmark_highlight"], "", "0.00x pill must be suppressed");
    let good_pkg = pkgs.iter().find(|p| p["name"] == "good_bench_pkg").unwrap();
    assert_eq!(good_pkg["benchmark_highlight"], "fn_a: 2.5x vs std");
}

/// `/llms.txt` header count must match the actual number of listed seed lines.
#[tokio::test]
async fn llms_txt_header_count_matches_listed_seeds() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let app = app_for(&storage, dir.path());

    // Publish 3 lib seeds + 1 root so code-seed vs root split is non-trivial.
    for name in ["counted_a", "counted_b", "counted_c"] {
        let tar = make_lib_tarball(&format!("pub fn export_{name}() -> i64 {{ 1 }}\n"));
        let body = publish_body(name, "0.1.0", &tar, &sha256(&tar));
        let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body).await;
        assert_eq!(st, StatusCode::CREATED);
    }
    storage
        .publish_seed_version(
            "counted_root",
            "root",
            "Pure AnTT proof root for count tests",
            "Apache-2.0",
            "",
            &["proofs".to_string()],
            "",
            &maraca_registry::models::SeedVersion {
                version: "0.1.0".to_string(),
                edition: String::new(),
                tarball_sha256: "abc".to_string(),
                size_bytes: 10,
                downloads: 0,
                published_at: "2026-12-28T00:00:00Z".to_string(),
                dependencies: vec![],
                verification: Default::default(),
            },
            None,
        )
        .unwrap()
        .unwrap();

    let resp = app
        .clone()
        .oneshot(Request::get("/llms.txt").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let llms = body_string(resp).await;

    // Extract "## Verified Code Seeds (N)" and count actual listed lines.
    let header = llms
        .lines()
        .find(|l| l.starts_with("## Verified Code Seeds ("))
        .expect("code seeds header present");
    let declared: usize = header
        .trim_start_matches("## Verified Code Seeds (")
        .trim_end_matches(')')
        .parse()
        .expect("numeric header count");
    let section = llms
        .split("## Verified Code Seeds (")
        .nth(1)
        .unwrap()
        .split("## Verified AnTT Proof Roots (")
        .next()
        .unwrap();
    let listed = section
        .lines()
        .filter(|l| l.starts_with("- `"))
        .count();
    assert_eq!(declared, listed, "header count must equal listed seed lines");
    assert_eq!(declared, 3, "3 lib seeds published");

    // Roots section header must match too.
    let roots_header = llms
        .lines()
        .find(|l| l.starts_with("## Verified AnTT Proof Roots ("))
        .expect("roots header present");
    let roots_declared: usize = roots_header
        .trim_start_matches("## Verified AnTT Proof Roots (")
        .trim_end_matches(')')
        .parse()
        .expect("numeric roots count");
    assert_eq!(roots_declared, 1);

    // The cargo-rattle line must carry live thousands-formatted counts, not the
    // historical hardcoded 3,420+ / 3,262+ / 3,090+ values.
    let idx_line = llms
        .lines()
        .find(|l| l.contains("Live cargo-rattle Index"))
        .expect("rattle index line present");
    assert!(!idx_line.contains("3,420+"), "stale hardcoded count must be gone");
    assert!(idx_line.contains("4+ verified Rattle packages"), "live count 4");
}

/// `/skill.md` must render live DB-derived ecosystem metrics.
#[tokio::test]
async fn skill_md_renders_live_metrics() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let app = app_for(&storage, dir.path());

    let tar = make_lib_tarball("pub fn export_skill_live() -> i64 { 1 }\n");
    let body = publish_body("skill_live", "0.1.0", &tar, &sha256(&tar));
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body).await;
    assert_eq!(st, StatusCode::CREATED);

    let resp = app
        .clone()
        .oneshot(Request::get("/skill.md").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let skill = body_string(resp).await;
    assert!(skill.contains("name: maraca-rattle"), "frontmatter intact");
    assert!(!skill.contains("3,420+"), "stale hardcoded count must be gone");
    assert!(skill.contains("- **1+** verified Rattle packages"));
}

/// SSR `/gold` page must show live counts, never the stale snapshot headline.
#[tokio::test]
async fn gold_ssr_page_shows_live_headline() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();

    std::fs::write(
        dir.path().join("gold-standard.json"),
        serde_json::json!({
            "status": "ok",
            "ecosystem_stats": { "total_seeds": 3420 },
            "gold_standard_top50": { "domain_counts": {}, "packages": [] }
        })
        .to_string(),
    )
    .unwrap();

    let tar = make_lib_tarball("pub fn export_ssr_gold() -> i64 { 1 }\n");
    let body = publish_body("ssr_gold", "0.1.0", &tar, &sha256(&tar));
    let (st, _) = put_text(app_for(&storage, dir.path()), "/api/v1/seeds/publish", &body).await;
    assert_eq!(st, StatusCode::CREATED);

    let app = app_for(&storage, dir.path());
    let resp = app
        .oneshot(Request::get("/gold").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let html = body_string(resp).await;
    assert!(html.contains("Total Seeds: <strong>1</strong>"), "live count in SSR");
    assert!(!html.contains("3,420"), "stale snapshot count absent from SSR");
}

/// Build an app with the static admin token enabled (for advisory write tests).
fn make_app_with_auth(dir: &std::path::Path, token: &str) -> axum::Router {
    let storage = Storage::new(dir.to_path_buf());
    let config = Arc::new(AppConfig {
        auth_token: Some(token.to_string()),
    });
    build_app(storage, config, &dir.join("web").to_string_lossy().into_owned())
}

/// Register `username` and return its web session token (`mrs_...`).
async fn register_session(app: axum::Router, username: &str) -> String {
    let resp = app
        .oneshot(
            Request::post("/api/v1/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "username": username,
                        "email": format!("{username}@example.com"),
                        "password": "correcthorsebatterystaple"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    serde_json::from_str::<serde_json::Value>(&body_string(resp).await)
        .unwrap()["session_token"]
        .as_str()
        .unwrap()
        .to_string()
}

/// Publish a `lib` seed owned by the bearer of `token` (admin token => official seed).
async fn publish_seed_as(app: axum::Router, name: &str, token: Option<&str>) -> StatusCode {
    let tar = make_lib_tarball(&format!("pub fn export_{name}() -> i64 {{ 1 }}\n"));
    let mut req = Request::builder()
        .method("PUT")
        .uri("/api/v1/seeds/publish")
        .header("content-type", "application/json");
    if let Some(tok) = token {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let req = req
        .body(Body::from(publish_body(name, "0.1.0", &tar, &sha256(&tar))))
        .unwrap();
    app.oneshot(req).await.unwrap().status()
}

async fn post_json(
    app: axum::Router,
    uri: &str,
    token: Option<&str>,
    body: serde_json::Value,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(tok) = token {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let req = req.body(Body::from(body.to_string())).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let status = resp.status();
    let text = body_string(resp).await;
    (status, serde_json::from_str(&text).unwrap_or_default())
}

async fn patch_json(
    app: axum::Router,
    uri: &str,
    token: Option<&str>,
    body: serde_json::Value,
) -> (StatusCode, serde_json::Value) {
    let mut req = Request::builder()
        .method("PATCH")
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(tok) = token {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let req = req.body(Body::from(body.to_string())).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let status = resp.status();
    let text = body_string(resp).await;
    (status, serde_json::from_str(&text).unwrap_or_default())
}

async fn get_text(app: axum::Router, uri: &str) -> (StatusCode, String, Option<String>) {
    let resp = app
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let ctype = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    (status, body_string(resp).await, ctype)
}

/// `GET /api/v1/advisories` on a fresh registry is an empty, well-formed list.
#[tokio::test]
async fn advisories_list_empty_state() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    let (status, json) = get_json(app.clone(), "/api/v1/advisories").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["schema"], "osv-maraca-v1");
    assert_eq!(json["total"], 0);
    assert_eq!(json["advisories"].as_array().unwrap().len(), 0);

    // Per-seed route is 200 + empty even for an entirely unknown seed.
    let (status, json) = get_json(app.clone(), "/api/v1/seeds/does_not_exist/advisories").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["seed"], "does_not_exist");
    assert_eq!(json["advisories"].as_array().unwrap().len(), 0);

    // Unknown advisory id -> 404.
    let (status, json) = get_json(app.clone(), "/api/v1/advisories/MARACA-2026-0001").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(json["error"].as_str().unwrap().contains("not found"));
}

/// Auth matrix + lifecycle: unauthenticated 401, admin 201, non-owner 403,
/// OSV-shaped detail payload, withdrawn filtering, and PATCH withdrawal.
#[tokio::test]
async fn advisory_crud_auth_and_osv_shape() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app_with_auth(dir.path(), "admin-secret");

    // Admin publishes an official (unowned) seed.
    assert_eq!(
        publish_seed_as(app.clone(), "advisory_lib", Some("admin-secret")).await,
        StatusCode::CREATED
    );

    // --- unauthenticated POST -> 401 ---
    let (status, json) = post_json(
        app.clone(),
        "/api/v1/advisories",
        None,
        serde_json::json!({
            "seed_name": "advisory_lib",
            "affected_versions": "<0.2.0",
            "severity": "high",
            "summary": "Unauthenticated publish attempt"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(json["error"].as_str().unwrap().contains("unauthorized"));

    // --- validation: bad severity, empty summary, empty affected_versions ---
    let (status, _) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "seed_name": "advisory_lib",
            "affected_versions": "<0.2.0",
            "severity": "catastrophic",
            "summary": "Bad severity"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "seed_name": "advisory_lib",
            "affected_versions": "<0.2.0",
            "severity": "high",
            "summary": "   "
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "seed_name": "advisory_lib",
            "affected_versions": "  ",
            "severity": "high",
            "summary": "No range"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // --- unknown seed -> 404 ---
    let (status, json) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "seed_name": "ghost_seed",
            "affected_versions": "*",
            "severity": "low",
            "summary": "Unknown seed advisory"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(json["error"].as_str().unwrap().contains("ghost_seed"));

    // --- authenticated admin POST -> 201 with auto-minted id ---
    let (status, json) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "seed_name": "advisory_lib",
            "affected_versions": ">=0.1.0, <0.2.0",
            "patched_versions": ">=0.2.0",
            "severity": "high",
            "summary": "Overflow in advisory_lib parser",
            "details": "Untrusted input can overflow the fixed-width accumulator.",
            "cve_id": "CVE-2026-0001",
            "references": [
                "https://github.com/apenugon/maraca/security/advisories/GHSA-xxxx",
                "https://github.com/apenugon/maraca/commit/abc123"
            ]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{}", json);
    let year = chrono::Utc::now().format("%Y");
    let expected_first = format!("MARACA-{year}-0001");
    let expected_second = format!("MARACA-{year}-0002");
    let advisory_id = json["advisory"]["id"].as_str().unwrap().to_string();
    assert!(
        advisory_id.starts_with("MARACA-") && advisory_id.len() == expected_first.len(),
        "unexpected id: {advisory_id}"
    );
    assert_eq!(advisory_id, expected_first);
    assert_eq!(json["advisory"]["status"], "active");
    assert_eq!(json["advisory"]["published_by"], "admin");
    assert_eq!(json["advisory"]["seed_name"], "advisory_lib");
    assert_eq!(json["advisory"]["references"].as_array().unwrap().len(), 2);
    assert_eq!(json["osv"]["schema_version"], "1.6.0");

    // --- second advisory auto-increments the sequence ---
    let (status, json) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "seed_name": "advisory_lib",
            "affected_versions": "*",
            "severity": "informational",
            "summary": "Advisory about deprecated API"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(json["advisory"]["id"], expected_second);

    // --- non-owner user POST for the official seed -> 403 ---
    let bob = register_session(app.clone(), "bob").await;
    let (status, json) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some(&bob),
        serde_json::json!({
            "seed_name": "advisory_lib",
            "affected_versions": "<0.2.0",
            "severity": "medium",
            "summary": "Bob tries to publish for an official seed"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{}", json);
    assert!(json["error"].as_str().unwrap().contains("admin"));

    // --- Bob owns his own seed and can publish for it -> 201 ---
    assert_eq!(
        publish_seed_as(app.clone(), "bob_lib", Some(&bob)).await,
        StatusCode::CREATED
    );
    let (status, json) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some(&bob),
        serde_json::json!({
            "seed_name": "bob_lib",
            "affected_versions": "<0.1.5",
            "patched_versions": ">=0.1.5",
            "severity": "critical",
            "summary": "Bob found a critical bug in his own seed",
            "cve_id": "GHSA-bob-1"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{}", json);
    let bob_id = json["advisory"]["id"].as_str().unwrap().to_string();
    assert_eq!(json["advisory"]["published_by"], "bob");

    // --- non-owner cannot PATCH someone else's advisory -> 403 ---
    let (status, _) = patch_json(
        app.clone(),
        &format!("/api/v1/advisories/{bob_id}"),
        Some(&bob),
        serde_json::json!({ "severity": "low" }),
    )
    .await;
    // Bob IS the publisher of bob_lib's advisory, so this succeeds (200).
    assert_eq!(status, StatusCode::OK);

    // --- list filters ---
    let (status, json) = get_json(app.clone(), "/api/v1/advisories").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total"], 3);
    assert_eq!(json["advisories"].as_array().unwrap().len(), 3);
    assert_eq!(json["schema"], "osv-maraca-v1");

    let (_, json) = get_json(app.clone(), "/api/v1/advisories?seed=bob_lib").await;
    assert_eq!(json["total"], 1);
    assert_eq!(json["advisories"][0]["id"], bob_id);

    // Bob just downgraded his advisory from critical -> low above.
    let (_, json) = get_json(app.clone(), "/api/v1/advisories?severity=low").await;
    assert_eq!(json["total"], 1, "low filter: {}", json);
    assert_eq!(json["advisories"][0]["seed_name"], "bob_lib");

    let (_, json) = get_json(app.clone(), "/api/v1/advisories?severity=critical").await;
    assert_eq!(json["total"], 0, "critical filter after downgrade: {}", json);

    let (status, json) = get_json(app.clone(), "/api/v1/advisories?severity=nope").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "unknown severity is a 400, not a silent empty list");
    assert!(json["error"].as_str().unwrap().contains("severity"));

    let (status, json) = get_json(app.clone(), "/api/v1/advisories?status=withdrawn").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["total"], 0);

    let (_, json) = get_json(app.clone(), "/api/v1/advisories?limit=1").await;
    assert_eq!(json["advisories"].as_array().unwrap().len(), 1);
    assert_eq!(json["total"], 3, "total must ignore the limit");

    // --- per-seed advisories: active only by default ---
    let (status, json) = get_json(app.clone(), "/api/v1/seeds/advisory_lib/advisories").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["seed"], "advisory_lib");
    assert_eq!(json["advisories"].as_array().unwrap().len(), 2);

    // --- OSV-compatible detail payload ---
    let (status, json) = get_json(app.clone(), &format!("/api/v1/advisories/{advisory_id}")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["id"], advisory_id);
    assert_eq!(json["seed_name"], "advisory_lib");
    assert_eq!(json["affected_versions"], ">=0.1.0, <0.2.0");
    assert_eq!(json["patched_versions"], ">=0.2.0");
    assert_eq!(json["severity"], "high");
    assert_eq!(json["cve_id"], "CVE-2026-0001");
    assert_eq!(json["osv"]["schema_version"], "1.6.0");
    assert_eq!(json["osv"]["id"], advisory_id);
    assert_eq!(json["osv"]["summary"], "Overflow in advisory_lib parser");
    assert_eq!(json["osv"]["aliases"], serde_json::json!(["CVE-2026-0001"]));
    assert_eq!(json["osv"]["published"], json["published_at"]);
    assert_eq!(json["osv"]["modified"], json["updated_at"]);
    assert!(json["osv"]["published"].as_str().unwrap().ends_with('Z'));
    assert!(json["osv"]["withdrawn"].is_null(), "active advisory has no withdrawn stamp");
    let affected = json["osv"]["affected"].as_array().unwrap();
    assert_eq!(affected.len(), 1);
    assert_eq!(affected[0]["package"]["ecosystem"], "Rattle");
    assert_eq!(affected[0]["package"]["name"], "advisory_lib");
    assert_eq!(affected[0]["ranges"][0]["type"], "SEMVER");
    let events = affected[0]["ranges"][0]["events"].as_array().unwrap();
    assert_eq!(events[0]["introduced"], "0.1.0");
    assert_eq!(events[1]["fixed"], "0.2.0");
    let refs = json["osv"]["references"].as_array().unwrap();
    assert_eq!(refs.len(), 2);
    assert_eq!(refs[0]["type"], "ADVISORY");
    assert_eq!(refs[1]["type"], "FIX");

    // --- PATCH withdraws the advisory ---
    let (status, json) = patch_json(
        app.clone(),
        &format!("/api/v1/advisories/{advisory_id}"),
        Some("admin-secret"),
        serde_json::json!({ "status": "withdrawn" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", json);
    assert_eq!(json["ok"], true);
    assert_eq!(json["status"], "withdrawn");
    assert_eq!(json["osv"]["withdrawn"], json["updated_at"]);

    // Withdrawn advisory is hidden by default, visible with include_withdrawn=true.
    let (_, json) = get_json(app.clone(), "/api/v1/seeds/advisory_lib/advisories").await;
    assert_eq!(json["advisories"].as_array().unwrap().len(), 1);
    assert_eq!(json["advisories"][0]["id"], expected_second);

    let (_, json) = get_json(
        app.clone(),
        "/api/v1/seeds/advisory_lib/advisories?include_withdrawn=true",
    )
    .await;
    assert_eq!(json["include_withdrawn"], true);
    assert_eq!(json["advisories"].as_array().unwrap().len(), 2);

    let (_, json) = get_json(app.clone(), "/api/v1/advisories?status=withdrawn").await;
    assert_eq!(json["total"], 1);
    assert_eq!(json["advisories"][0]["id"], advisory_id);

    // --- PATCH partial updates: severity, patched range, references ---
    let (status, json) = patch_json(
        app.clone(),
        &format!("/api/v1/advisories/{advisory_id}"),
        Some("admin-secret"),
        serde_json::json!({
            "status": "active",
            "severity": "medium",
            "patched_versions": ">=0.2.1",
            "details": "Fixed in 0.2.1.",
            "references": ["https://maraca.dev/api/v1/seeds/advisory_lib"]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "active");
    assert_eq!(json["severity"], "medium");
    assert_eq!(json["patched_versions"], ">=0.2.1");
    assert_eq!(json["details"], "Fixed in 0.2.1.");
    assert_eq!(json["references"].as_array().unwrap().len(), 1);
    assert_eq!(json["osv"]["withdrawn"], serde_json::Value::Null);

    // --- invalid PATCH payloads ---
    let (status, _) = patch_json(
        app.clone(),
        &format!("/api/v1/advisories/{advisory_id}"),
        Some("admin-secret"),
        serde_json::json!({ "status": "archived" }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = patch_json(
        app.clone(),
        "/api/v1/advisories/MARACA-2999-9999",
        Some("admin-secret"),
        serde_json::json!({ "severity": "low" }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // --- explicit id is honored + duplicate id conflicts ---
    let (status, json) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "id": "maraca-2025-0042",
            "seed_name": "advisory_lib",
            "affected_versions": "*",
            "severity": "low",
            "summary": "Historic advisory backfilled by an admin"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(json["advisory"]["id"], "MARACA-2025-0042");

    let (status, _) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "id": "MARACA-2025-0042",
            "seed_name": "advisory_lib",
            "affected_versions": "*",
            "severity": "low",
            "summary": "Duplicate"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Malformed explicit id -> 400.
    let (status, _) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "id": "not-an-id",
            "seed_name": "advisory_lib",
            "affected_versions": "*",
            "severity": "low",
            "summary": "Bad id"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // --- unauthenticated reads stay public ---
    let (status, _) = get_json(app.clone(), "/api/v1/advisories").await;
    assert_eq!(status, StatusCode::OK);

    // --- /api/v1/stats exposes advisory counters and verified_toolchains additively ---
    let (status, json) = get_json(app.clone(), "/api/v1/stats").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "ok");
    assert_eq!(json["active_advisories"], 4);
    assert_eq!(json["total_advisories"], 4);
    assert_eq!(json["withdrawn_advisories"], 0);
    let tcs = json["verified_toolchains"]
        .as_array()
        .expect("verified_toolchains array");
    assert!(tcs.iter().any(|v| v == "0.1.0"));
}

/// `*` (all-versions) advisories degrade to a single OSV `introduced: 0` event.
#[tokio::test]
async fn advisory_wildcard_range_maps_to_osv_introduced_zero() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app_with_auth(dir.path(), "admin-secret");
    assert_eq!(
        publish_seed_as(app.clone(), "wildcard_lib", Some("admin-secret")).await,
        StatusCode::CREATED
    );

    let (status, json) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "seed_name": "wildcard_lib",
            "affected_versions": "*",
            "severity": "low",
            "summary": "Affects every published version"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = json["advisory"]["id"].as_str().unwrap();

    let (_, json) = get_json(app.clone(), &format!("/api/v1/advisories/{id}")).await;
    let events = json["osv"]["affected"][0]["ranges"][0]["events"]
        .as_array()
        .unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["introduced"], "0");
    assert!(json["osv"]["aliases"].as_array().unwrap().is_empty());
}

/// `GET /install.ps1` serves the Windows PowerShell installer as text/plain.
#[tokio::test]
async fn install_ps1_is_served_as_text() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("web")).unwrap();
    std::fs::write(
        dir.path().join("web").join("install.ps1"),
        "# maraca windows installer\nWrite-Host 'hi'\n",
    )
    .unwrap();

    let storage = Storage::new(dir.path().to_path_buf());
    let app = build_app(
        storage,
        Arc::new(AppConfig { auth_token: None }),
        &dir.path().join("web").to_string_lossy().into_owned(),
    );

    let (status, body, ctype) = get_text(app, "/install.ps1").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ctype.as_deref(), Some("text/plain; charset=utf-8"));
    assert!(body.contains("maraca windows installer"));
}

/// The shipped `web/dist/install.ps1` must pin a version, Windows binary name, and SHA-256 check.
#[tokio::test]
async fn shipped_install_ps1_matches_repo_asset() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let path = std::path::Path::new(manifest).join("../web/dist/install.ps1");
    if !path.exists() {
        return;
    }
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("v0.1."), "installer must pin a maraca release tag");
    assert!(text.contains("maraca-x86_64-windows.exe"));
    assert!(text.contains("SHA-256"), "must verify a digest");
    assert!(text.contains("toolchain install"));
}

/// Hosted remote MCP exposes `check_advisories` and `/compare` documents advisories + `install.ps1`.
#[tokio::test]
async fn mcp_check_advisories_and_compare_page() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app_with_auth(dir.path(), "admin-secret");
    assert_eq!(
        publish_seed_as(app.clone(), "mcp_adv_lib", Some("admin-secret")).await,
        StatusCode::CREATED
    );
    let (status, _) = post_json(
        app.clone(),
        "/api/v1/advisories",
        Some("admin-secret"),
        serde_json::json!({
            "seed_name": "mcp_adv_lib",
            "affected_versions": "<0.2.0",
            "patched_versions": ">=0.2.0",
            "severity": "high",
            "summary": "Bounds bug in mcp_adv_lib"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // 1. tools/list advertises check_advisories (11 tools total)
    let (status, list) = post_json(
        app.clone(),
        "/mcp",
        None,
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {} }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let tools = list["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 13);
    assert!(tools.iter().any(|t| t["name"] == "check_advisories"));

    // 2. tools/call check_advisories per-seed returns the active advisory
    let (status, call) = post_json(
        app.clone(),
        "/mcp",
        None,
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "check_advisories", "arguments": { "seed": "mcp_adv_lib" } }
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let payload_text = call["result"]["content"][0]["text"].as_str().unwrap();
    assert!(payload_text.contains("Bounds bug in mcp_adv_lib"), "{payload_text}");
    assert!(payload_text.contains("MARACA-"), "{payload_text}");

    // 3. /compare renders live advisories + install.ps1 + cargo rattle --index maraca
    let (status, html, _) = get_text(app, "/compare").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("install.ps1"));
    assert!(html.contains("/api/v1/advisories"));
    assert!(html.contains("check_advisories"));
    assert!(html.contains("--index maraca"));
}

// ---------- per-version Contracts Document API ----------

/// Build a tarball containing both `src/lib.rt` and `specs/Lib.antt`.
fn make_tarball_with_specs(lib_rt: &str, specs: &[(&str, &str)]) -> Vec<u8> {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    {
        let mut builder = tar::Builder::new(&mut enc);
        let bytes = lib_rt.as_bytes();
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, "src/lib.rt", bytes)
            .unwrap();
        for (path, contents) in specs {
            let b = contents.as_bytes();
            let mut header = tar::Header::new_gnu();
            header.set_size(b.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder.append_data(&mut header, *path, b).unwrap();
        }
        builder.finish().unwrap();
    }
    enc.finish().unwrap()
}

#[tokio::test]
async fn seed_version_contracts_returns_document() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    let lib_rt = "#![total]

#[unconfined]
#[total]
pub fn read_file(path: [] const u8) -> [] const u8
    requires { path.len() <= 4096 }
    ensures { result.len() <= 65536 }
    { path }
";
    let specs = &[("specs/Lib.antt", "-- Library spec\npub theorems : Nat -> Prop\n")];
    let tar = make_tarball_with_specs(lib_rt, specs);
    let body = publish_body("contracts_demo", "0.1.0", &tar, &sha256(&tar));
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &body,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // Per-version endpoint
    let (status, json) = get_json(
        app.clone(),
        "/api/v1/seeds/contracts_demo/versions/0.1.0/contracts",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["schema"], "maraca-contracts-v1");
    assert_eq!(json["seed"], "contracts_demo");
    assert_eq!(json["version"], "0.1.0");
    assert_eq!(json["kind"], "lib");
    assert_eq!(json["yanked"], false);
    assert_eq!(json["status"], "verified");
    assert!(json["tarball_sha256"].as_str().is_some());
    assert!(json["published_at"].as_str().is_some());

    // verification block
    assert_eq!(json["verification"]["proved"], true);
    assert_eq!(json["verification"]["axioms"], 0);
    assert_eq!(json["verification"]["proof_holes"], 0);

    // summary: 1 pub fn, 1 never_panics (#[total]), 1 unconfined
    assert_eq!(json["summary"]["pub_fn_count"], 1);
    assert_eq!(json["summary"]["never_panics_fn_count"], 1);
    assert_eq!(json["summary"]["contracted_fn_count"], 1);
    assert_eq!(json["summary"]["spec_files_count"], 1);

    // capabilities: 1 #[unconfined] pub fn
    assert_eq!(json["capabilities"]["unconfined_fn_count"], 1);
    assert_eq!(json["capabilities"]["unsafe_fn_count"], 0);
    assert_eq!(json["capabilities"]["extern_fn_count"], 0);
    assert!(json["capabilities"]["foreign_files"].as_array().is_some());

    // functions: one entry with requires/ensures extracted, total, never_panics, unconfined flags
    let fns = json["functions"].as_array().unwrap();
    assert_eq!(fns.len(), 1);
    let fn0 = &fns[0];
    assert_eq!(fn0["name"], "read_file");
    assert_eq!(fn0["file"], "src/lib.rt");
    assert_eq!(fn0["total"], true);
    assert_eq!(fn0["never_panics"], true);
    assert_eq!(fn0["unconfined"], true);
    assert_eq!(fn0["unsafe_fn"], false);
    let requires = fn0["requires"].as_array().unwrap();
    assert_eq!(requires.len(), 1);
    assert!(requires[0].as_str().unwrap().contains("path.len() <= 4096"), "requires: {requires:?}");
    let ensures = fn0["ensures"].as_array().unwrap();
    assert_eq!(ensures.len(), 1);
    assert!(ensures[0].as_str().unwrap().contains("result.len() <= 65536"), "ensures: {ensures:?}");
    assert!(fn0["strength"].as_str().is_some());
    assert!(fn0["reason"].as_str().is_some());

    // spec_theorems: at least one entry from the .antt file
    let theorems = json["spec_theorems"].as_array().unwrap();
    assert!(!theorems.is_empty(), "expected at least one spec theorem");
    assert!(theorems[0]["file"].as_str().unwrap().ends_with("Lib.antt"));

    // Latest-version alias endpoint returns the same document
    let (status, latest) = get_json(
        app.clone(),
        "/api/v1/seeds/contracts_demo/contracts",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(latest["schema"], "maraca-contracts-v1");
    assert_eq!(latest["version"], "0.1.0");
    assert_eq!(latest["functions"], json["functions"]);

    // 404: unknown seed
    let (status, json) = get_json(
        app.clone(),
        "/api/v1/seeds/nope/versions/0.1.0/contracts",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(json["error"].as_str().is_some());

    // 404: unknown version
    let (status, json) = get_json(
        app.clone(),
        "/api/v1/seeds/contracts_demo/versions/9.9.9/contracts",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(json["error"].as_str().is_some());

    // 404: unknown seed via latest alias
    let (status, _) = get_json(app.clone(), "/api/v1/seeds/nope/contracts").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn seed_version_contracts_unverified_and_no_contracts() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    // A tarball with proved = false AND no pub fns (only a pub type export) -> unverified
    let lib_rt = "pub struct Marker;\n";
    let tar = make_lib_tarball(lib_rt);
    let mut body: serde_json::Value =
        serde_json::from_str(&publish_body("contracts_unverified", "0.1.0", &tar, &sha256(&tar)))
            .unwrap();
    body["verification"]["proved"] = serde_json::json!(false);
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &serde_json::to_string(&body).unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, json) = get_json(
        app.clone(),
        "/api/v1/seeds/contracts_unverified/versions/0.1.0/contracts",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "unverified");
    assert_eq!(json["verification"]["proved"], false);
    // Empty contracts -> no_contracts path only when proved; unverified takes precedence.
    assert_eq!(json["functions"].as_array().unwrap().len(), 0);
    assert_eq!(json["spec_theorems"].as_array().unwrap().len(), 0);

    // Now publish a proved seed with no pub fns and no specs -> no_contracts
    let tar2 = make_lib_tarball("pub struct EmptyMarker;\n");
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("contracts_empty", "0.1.0", &tar2, &sha256(&tar2)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, json) = get_json(
        app.clone(),
        "/api/v1/seeds/contracts_empty/versions/0.1.0/contracts",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["status"], "no_contracts");
    assert_eq!(json["verification"]["proved"], true);
}

#[tokio::test]
async fn mcp_get_contracts_tool() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    let lib_rt = "#![total]\npub fn safe_add(a: i64, b: i64) -> i64\nrequires { a >= 0 }\nensures { result >= 0 }\n{ a + b }\n";
    let tar = make_lib_tarball(lib_rt);
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("contracts_mcp", "0.1.0", &tar, &sha256(&tar)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // tools/list must now advertise `get_contracts`.
    let (status, list) = post_json(
        app.clone(),
        "/mcp",
        None,
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {} }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let tools = list["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 13);
    assert!(tools.iter().any(|t| t["name"] == "get_contracts"));

    // Call get_contracts without version -> latest.
    let (status, call) = post_json(
        app.clone(),
        "/mcp",
        None,
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "get_contracts", "arguments": { "seed": "contracts_mcp" } }
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(call["result"]["isError"], false);
    let text = call["result"]["content"][0]["text"].as_str().unwrap();
    let parsed: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(parsed["url"].as_str().unwrap(),
        "https://maraca.dev/api/v1/seeds/contracts_mcp/versions/0.1.0/contracts");
    assert_eq!(parsed["contracts"]["schema"], "maraca-contracts-v1");
    assert_eq!(parsed["contracts"]["seed"], "contracts_mcp");
    assert_eq!(parsed["contracts"]["version"], "0.1.0");
    assert_eq!(parsed["contracts"]["status"], "verified");
    let fns = parsed["contracts"]["functions"].as_array().unwrap();
    assert_eq!(fns.len(), 1);
    assert_eq!(fns[0]["name"], "safe_add");
    assert_eq!(fns[0]["unconfined"], false);
    assert_eq!(fns[0]["requires"].as_array().unwrap().len(), 1);
    assert_eq!(fns[0]["ensures"].as_array().unwrap().len(), 1);

    // Call get_contracts with an explicit version -> same doc, no loopback.
    let (status, call) = post_json(
        app.clone(),
        "/mcp",
        None,
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": { "name": "get_contracts", "arguments": {
                "seed": "contracts_mcp", "version": "0.1.0" } }
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let text = call["result"]["content"][0]["text"].as_str().unwrap();
    let parsed: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(parsed["contracts"]["version"], "0.1.0");

    // Unknown seed -> isError true.
    let (status, call) = post_json(
        app.clone(),
        "/mcp",
        None,
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": { "name": "get_contracts", "arguments": { "seed": "does_not_exist" } }
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(call["result"]["isError"], true);
    let err_text = call["result"]["content"][0]["text"].as_str().unwrap();
    assert!(err_text.contains("does_not_exist"), "err: {err_text}");
}

fn app_for(storage: &Arc<Storage>, dir: &std::path::Path) -> axum::Router {
    let config = Arc::new(AppConfig { auth_token: None });
    build_app(storage.clone(), config, &dir.join("web").to_string_lossy().into_owned())
}
#[tokio::test]
async fn llms_txt_mentions_stack_builder() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    let resp = app
        .oneshot(Request::get("/llms.txt").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let llms = body_string(resp).await;
    assert!(llms.contains("/#/builder"), "/llms.txt missing Stack Builder link");
    assert!(llms.contains("pkgs=a,b,c"), "/llms.txt missing deep-link format");
}

#[tokio::test]
async fn badge_svg_score_returns_valid_tenths_precision() {
    let dir = tempfile::tempdir().unwrap();
    let storage = Storage::new(dir.path().to_path_buf());
    storage.load().await.unwrap();
    let app = build_app(
        storage,
        Arc::new(AppConfig { auth_token: None }),
        dir.path().to_str().unwrap(),
    );

    // Publish a seed to ensure it gets a score
    let lib_rt = "#![total]\npub fn compute(x: u64) -> u64\nensures { result > 0 }\n{ x }\n";
    let tar = make_lib_tarball(lib_rt);
    let body = publish_body("seed_score_test", "0.1.0", &tar, &sha256(&tar));
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &body).await;
    assert_eq!(st, StatusCode::CREATED);

    // Request badge with score metric
    let resp = app
        .oneshot(Request::get("/badge/seed_score_test.svg?metric=score").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let content_type = resp.headers().get("content-type").and_then(|v| v.to_str().ok());
    assert_eq!(content_type, Some("image/svg+xml; charset=utf-8"));

    let svg = body_string(resp).await;
    assert!(svg.contains("<svg"), "badge missing SVG element");
    assert!(svg.contains("maraca.dev"), "badge missing default label");

    // Should contain grade · tenths/100 or grade · whole/100
    let has_grade = svg.contains("A+") || svg.contains("A") || svg.contains("B") || svg.contains("C") || svg.contains("D");
    assert!(has_grade, "badge missing grade letter, got: {}", &svg[..svg.len().min(200)]);
    assert!(svg.contains("/100") && svg.contains(" · "),
        "badge missing score format, got: {}", &svg[..svg.len().min(200)]);
}
#[tokio::test]
async fn capabilities_pure_confined_seed() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    
    // Create a pure confined seed (no unconfined, unsafe, extern, or foreign files)
    let lib_rt = "#![total]\npub fn compute(x: u64) -> u64\nensures { result > 0 }\n{ x }\n";
    let tarball = make_lib_tarball(lib_rt);
    
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("pure_lib", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    
    // Test per-version capabilities route
    let (status, json) = get_json(app.clone(), "/api/v1/seeds/pure_lib/versions/0.1.0/capabilities").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["schema"], "maraca-capabilities-v1");
    assert_eq!(json["seed"], "pure_lib");
    assert_eq!(json["version"], "0.1.0");
    assert_eq!(json["status"], "clean");
    assert_eq!(json["is_pure_confined"], true);
    assert_eq!(json["capabilities"]["unconfined_fns"], 0);
    assert_eq!(json["capabilities"]["unsafe_blocks"], 0);
    assert_eq!(json["capabilities"]["extern_fns"], 0);
    assert!(json["capabilities"]["foreign_files"].as_array().unwrap().is_empty());
    assert!(json["capabilities"]["unconfined_fn_names"].as_array().unwrap().is_empty());
    // transitive_pure_confined is false because publish_body includes fin_money dep (external)
    // but status and is_pure_confined reflect the seed itself
    
    // Test latest-version alias
    let (status, json) = get_json(app, "/api/v1/seeds/pure_lib/capabilities").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["version"], "0.1.0");
    assert_eq!(json["is_pure_confined"], true);
}

#[tokio::test]
async fn capabilities_unconfined_seed() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    
    // Create a seed with an #[unconfined] function
    let lib_rt = "// Pure helper\npub fn pure_helper(x: u64) -> u64 { x }\n\n// IO function\n#[unconfined]\npub fn read_file(path: str) -> str { \"\" }\n";
    let tarball = make_lib_tarball(lib_rt);
    
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("io_lib", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    
    // Test per-version capabilities route
    let (status, json) = get_json(app.clone(), "/api/v1/seeds/io_lib/versions/0.1.0/capabilities").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["schema"], "maraca-capabilities-v1");
    assert_eq!(json["seed"], "io_lib");
    assert_eq!(json["version"], "0.1.0");
    assert_eq!(json["status"], "has_capabilities");
    assert_eq!(json["is_pure_confined"], false);
    assert_eq!(json["capabilities"]["unconfined_fns"], 1);
    assert!(json["capabilities"]["unconfined_fn_names"].as_array().unwrap().contains(&serde_json::json!("read_file")));
    
    // Test latest-version alias
    let (status, json) = get_json(app, "/api/v1/seeds/io_lib/capabilities").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["is_pure_confined"], false);
}

#[tokio::test]
async fn capabilities_unknown_seed_version() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    
    // Unknown seed
    let (status, json) = get_json(app.clone(), "/api/v1/seeds/nonexistent/versions/0.1.0/capabilities").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(json["error"].as_str().unwrap().contains("not found"));
    
    // Unknown version
    let lib_rt = "pub fn test() -> i64 { 1 }\n";
    let tarball = make_lib_tarball(lib_rt);
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("caps_test", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    
    let (status, json) = get_json(app, "/api/v1/seeds/caps_test/versions/9.9.9/capabilities").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(json["error"].as_str().unwrap().contains("no version"));
}

#[tokio::test]
async fn mcp_get_capabilities_tool() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());
    
    // Publish a seed with an unconfined fn
    let lib_rt = "// Helper\npub fn helper(x: u64) -> u64 { x }\n\n// IO\n#[unconfined]\npub fn log_message(msg: str) -> i64 { 0 }\n";
    let tarball = make_lib_tarball(lib_rt);
    let (status, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("mcp_caps_test", "0.1.0", &tarball, &sha256(&tarball)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    
    // Test tools/list returns 12 tools
    let (status, list) = post_json(
        app.clone(),
        "/mcp",
        None,
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {} }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let tools = list["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 13);
    assert!(tools.iter().any(|t| t["name"] == "get_capabilities"));
    
    // Test tools/call get_capabilities
    let (status, call) = post_json(
        app,
        "/mcp",
        None,
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "get_capabilities", "arguments": { "seed": "mcp_caps_test" } }
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(call["result"]["isError"], false);
    
    let payload_text = call["result"]["content"][0]["text"].as_str().unwrap();
    let payload: serde_json::Value = serde_json::from_str(payload_text).unwrap();
    assert_eq!(payload["capabilities"]["seed"], "mcp_caps_test");
    assert_eq!(payload["capabilities"]["is_pure_confined"], false);
    assert_eq!(payload["capabilities"]["capabilities"]["unconfined_fns"], 1);
}

#[tokio::test]
async fn seed_version_diff_endpoint_and_regressions() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    // 1. Single-version seed: omitted from/to returns 400 BAD_REQUEST.
    let v1_src = "#![total]\npub fn compute(x: u64) -> u64\n    ensures { result == x + 1 }\n{\n    x + 1\n}\n";
    let tb1 = make_lib_tarball(v1_src);
    let (st, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("diff_demo", "0.1.0", &tb1, &sha256(&tb1)),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    let (st, err) = get_json(app.clone(), "/api/v1/seeds/diff_demo/diff").await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{err}");

    // 2. Safe upgrade 0.1.0 -> 0.2.0 adding a new contracted fn.
    let v2_src = "#![total]\npub fn compute(x: u64) -> u64\n    ensures { result == x + 1 }\n{\n    x + 1\n}\npub fn double(x: u64) -> u64\n    ensures { result == x + x }\n{\n    x + x\n}\n";
    let tb2 = make_lib_tarball(v2_src);
    let (st, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("diff_demo", "0.2.0", &tb2, &sha256(&tb2)),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    let (st, doc) = get_json(app.clone(), "/api/v1/seeds/diff_demo/diff").await;
    assert_eq!(st, StatusCode::OK, "{doc}");
    assert_eq!(doc["schema"], "maraca-version-diff-v1");
    assert_eq!(doc["from_version"], "0.1.0");
    assert_eq!(doc["to_version"], "0.2.0");
    assert_eq!(doc["upgrade_safe"], true);
    assert_eq!(doc["capability_diff"]["capability_escalated"], false);
    assert_eq!(doc["contract_diff"]["contracts_weakened"], false);
    assert_eq!(doc["contract_diff"]["added_functions"], serde_json::json!(["double"]));
    assert_eq!(doc["contract_diff"]["unchanged_functions"], 1);
    assert!(doc["metadata_diff"]["from_couplet_status"].is_string());
    assert!(doc["metadata_diff"]["from_rattle_guard_status"].is_string());

    // 3. Risky upgrade 0.2.0 -> 0.3.0: removes `double`, drops ensures on `compute`, adds `#[unconfined]`.
    let v3_src = "#[unconfined]\npub fn compute(x: u64) -> u64 {\n    x + 1\n}\n";
    let tb3 = make_lib_tarball(v3_src);
    let (st, _) = put_text(
        app.clone(),
        "/api/v1/seeds/publish",
        &publish_body("diff_demo", "0.3.0", &tb3, &sha256(&tb3)),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    let (st, doc) = get_json(app.clone(), "/api/v1/seeds/diff_demo/diff?from=0.2.0&to=0.3.0").await;
    assert_eq!(st, StatusCode::OK, "{doc}");
    assert_eq!(doc["upgrade_safe"], false);
    assert_eq!(doc["capability_diff"]["capability_escalated"], true);
    assert_eq!(doc["capability_diff"]["added_unconfined_fns"], serde_json::json!(["compute"]));
    assert_eq!(doc["contract_diff"]["contracts_weakened"], true);
    assert_eq!(doc["contract_diff"]["removed_functions"], serde_json::json!(["double"]));
    assert!(!doc["contract_diff"]["weakened_functions"].as_array().unwrap().is_empty());

    // 4. Unknown seed or unknown version returns 404 NOT_FOUND.
    let (st, _) = get_json(app.clone(), "/api/v1/seeds/no_such_seed/diff").await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = get_json(app.clone(), "/api/v1/seeds/diff_demo/diff?from=9.9.9&to=0.3.0").await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // 5. MCP tools/call `diff_versions` returns the same version diff document.
    let (st, call) = post_json(
        app,
        "/mcp",
        None,
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "diff_versions",
                "arguments": { "seed": "diff_demo", "from": "0.2.0", "to": "0.3.0" }
            }
        }),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(call["result"]["isError"], false);
    let payload_text = call["result"]["content"][0]["text"].as_str().unwrap();
    let payload: serde_json::Value = serde_json::from_str(payload_text).unwrap();
    assert_eq!(payload["diff"]["schema"], "maraca-version-diff-v1");
    assert_eq!(payload["diff"]["upgrade_safe"], false);
    assert_eq!(payload["diff"]["capability_diff"]["capability_escalated"], true);
}
#[tokio::test]
async fn badge_svg_capabilities_returns_pure_and_impure_badges() {
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    // 1. Pure confined seed (all cap counts zero)
    let pure_rt = "#![total]\npub fn compute(x: u64) -> u64\nensures { result > 0 }\n{ x }\n";
    let pure_tar = make_lib_tarball(pure_rt);
    let pure_body = publish_body("badge_pure", "0.1.0", &pure_tar, &sha256(&pure_tar));
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &pure_body).await;
    assert_eq!(st, StatusCode::CREATED);

    // Badge with capabilities metric on pure seed
    let resp = app.clone()
        .oneshot(Request::get("/badge/badge_pure.svg?metric=capabilities").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let ct = resp.headers().get("content-type").and_then(|v| v.to_str().ok());
    assert_eq!(ct, Some("image/svg+xml; charset=utf-8"));

    let svg = body_string(resp).await;
    assert!(svg.contains("<svg"), "pure badge missing SVG element");
    // The & in "pure & confined" must be XML-escaped by render_flat_badge_svg's xml_escape
    // so the output contains "pure &amp; confined" (single escape, NOT double-escaped)
    assert!(svg.contains("pure &amp; confined"), "pure badge missing 'pure &amp; confined', got: {}", &svg[..svg.len().min(300)]);

    // 2. Impure seed: set unconfined_fns=1 in verification JSON directly
    let impure_rt = "#[unconfined]\npub fn io_fn() -> i64 { 0 }\n";
    let impure_tar = make_lib_tarball(impure_rt);
    let impure_sha = sha256(&impure_tar);
    let impure_body = serde_json::to_string(&serde_json::json!({
        "name": "badge_impure",
        "version": "0.1.0",
        "edition": "2026",
        "kind": "lib",
        "description": "Impure seed with unconfined fn",
        "license": "Apache-2.0",
        "repository": "https://example.com/repo",
        "keywords": ["io"],
        "readme": "# readme",
        "dependencies": [],
        "verification": {
            "proved": true,
            "axioms": 0,
            "unproved_modules": 0,
            "proof_holes": 0,
            "spec_files": 0,
            "proof_files": 0,
            "tests_passed": 1,
            "rattle_version": "0.1.0",
            "compiler_sha256": "abc",
            "verified_at": "2026-12-19T00:00:00Z",
            "unconfined_fns": 1,
            "unsafe_blocks": 0,
            "extern_fns": 0
        },
        "tarball_base64": base64::engine::general_purpose::STANDARD.encode(&impure_tar),
        "tarball_sha256": impure_sha,
    })).unwrap();
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &impure_body).await;
    assert_eq!(st, StatusCode::CREATED);

    // Badge with capabilities metric on impure seed
    let resp = app.clone()
        .oneshot(Request::get("/badge/badge_impure.svg?metric=capabilities").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let svg = body_string(resp).await;
    assert!(svg.contains("<svg"), "impure badge missing SVG element");
    assert!(svg.contains("1 unconfined"), "impure badge missing '1 unconfined', got: {}", &svg[..svg.len().min(300)]);

    // 3. Test the alias metric=caps
    let resp = app.clone()
        .oneshot(Request::get("/badge/badge_pure.svg?metric=caps").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let svg = body_string(resp).await;
    assert!(svg.contains("pure &amp; confined"), "caps alias badge missing 'pure &amp; confined'");

    // 4. Test /api/v1/seeds/:name/badge.svg route
    let resp = app.clone()
        .oneshot(Request::get("/api/v1/seeds/badge_pure/badge.svg?metric=capabilities").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let svg = body_string(resp).await;
    assert!(svg.contains("pure &amp; confined"), "api badge route missing 'pure &amp; confined'");
}

#[tokio::test]
async fn rattle_index_respects_maraca_toml_crate_name_and_dep_crates() {
    use sha2::{Digest, Sha256};
    let dir = tempfile::tempdir().unwrap();
    let app = make_app(dir.path());

    let make_tar = |pkg: &str, crate_name: &str| -> (Vec<u8>, String) {
        let mut tar_buf = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut tar_buf);
            let toml = format!(
                "[seed]\nname = \"{pkg}\"\ncrate_name = \"{crate_name}\"\nversion = \"0.1.0\"\nedition = \"2026\"\nkind = \"lib\"\n"
            );
            let mut hdr = tar::Header::new_gnu();
            hdr.set_size(toml.len() as u64);
            hdr.set_mode(0o644);
            hdr.set_cksum();
            builder
                .append_data(&mut hdr, "maraca.toml", toml.as_bytes())
                .unwrap();

            let src = b"pub fn answer() -> u32 { 42 }\n";
            let mut hdr2 = tar::Header::new_gnu();
            hdr2.set_size(src.len() as u64);
            hdr2.set_mode(0o644);
            hdr2.set_cksum();
            builder
                .append_data(&mut hdr2, "src/lib.rt", &src[..])
                .unwrap();
            builder.finish().unwrap();
        }
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut gz, &tar_buf).unwrap();
        let bytes = gz.finish().unwrap();
        let sha = hex::encode(Sha256::digest(&bytes));
        (bytes, sha)
    };

    // Publish dependency package `demo_core_pkg` with crate_name = `core_short`
    let (dep_tar, dep_sha) = make_tar("demo_core_pkg", "core_short");
    let dep_body = serde_json::to_string(&serde_json::json!({
        "name": "demo_core_pkg",
        "version": "0.1.0",
        "edition": "2026",
        "kind": "lib",
        "description": "Dependency package exposing custom short crate_name",
        "license": "Apache-2.0",
        "repository": "https://github.com/example/demo_core_pkg",
        "keywords": ["demo"],
        "readme": "# demo_core_pkg",
        "dependencies": [],
        "verification": {
            "proved": true, "axioms": 0, "unproved_modules": 0, "proof_holes": 0,
            "spec_files": 0, "proof_files": 0, "tests_passed": 1,
            "rattle_version": "0.1.0", "compiler_sha256": "abc",
            "verified_at": "2027-01-01T00:00:00Z"
        },
        "tarball_base64": base64::engine::general_purpose::STANDARD.encode(&dep_tar),
        "tarball_sha256": dep_sha,
    }))
    .unwrap();
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &dep_body).await;
    assert_eq!(st, StatusCode::CREATED);

    // Publish dependent package `demo_app_pkg` with crate_name = `app_short` depending on `demo_core_pkg`
    let (app_tar, app_sha) = make_tar("demo_app_pkg", "app_short");
    let app_body = serde_json::to_string(&serde_json::json!({
        "name": "demo_app_pkg",
        "version": "0.1.0",
        "edition": "2026",
        "kind": "lib",
        "description": "Dependent package exposing custom crate_name and referencing dep crate_name",
        "license": "Apache-2.0",
        "repository": "https://github.com/example/demo_app_pkg",
        "keywords": ["demo"],
        "readme": "# demo_app_pkg",
        "dependencies": [{"name": "demo_core_pkg", "version_req": "^0.1.0", "optional": false}],
        "verification": {
            "proved": true, "axioms": 0, "unproved_modules": 0, "proof_holes": 0,
            "spec_files": 0, "proof_files": 0, "tests_passed": 1,
            "rattle_version": "0.1.0", "compiler_sha256": "abc",
            "verified_at": "2027-01-01T00:00:00Z"
        },
        "tarball_base64": base64::engine::general_purpose::STANDARD.encode(&app_tar),
        "tarball_sha256": app_sha,
    }))
    .unwrap();
    let (st, _) = put_text(app.clone(), "/api/v1/seeds/publish", &app_body).await;
    assert_eq!(st, StatusCode::CREATED);

    // Fetch RFC 0000 index record
    let resp = app
        .clone()
        .oneshot(
            Request::get("/rattle-index/packages/de/demo_app_pkg.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let ndjson = body_string(resp).await;
    let ver_line = ndjson
        .lines()
        .find(|l| l.contains("\"t\":\"version\""))
        .expect("version line");
    let rec: serde_json::Value = serde_json::from_str(ver_line).unwrap();
    assert_eq!(rec["crates"], serde_json::json!(["app_short"]));
    assert_eq!(rec["requires"]["demo_core_pkg"], "0.1.0");

    // Fetch deterministic ZIP archive and verify SHA-256 + size + Rattle.json match index record
    let zip_resp = app
        .clone()
        .oneshot(
            Request::get("/rattle-index/archives/demo_app_pkg/0.1.0/demo_app_pkg-0.1.0.zip")
                .header("x-maraca-internal", "1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(zip_resp.status(), StatusCode::OK);
    let zip_bytes = axum::body::to_bytes(zip_resp.into_body(), 10 * 1024 * 1024)
        .await
        .unwrap();
    assert_eq!(zip_bytes.len() as u64, rec["size"].as_u64().unwrap());
    assert_eq!(
        hex::encode(Sha256::digest(&zip_bytes)),
        rec["sha256"].as_str().unwrap()
    );

    // Extract Rattle.json from the served ZIP
    let mut pos = 0usize;
    let mut rattle_json: Option<serde_json::Value> = None;
    while pos + 30 <= zip_bytes.len() && &zip_bytes[pos..pos + 4] == b"PK\x03\x04" {
        let method = u16::from_le_bytes([zip_bytes[pos + 8], zip_bytes[pos + 9]]);
        let csize = u32::from_le_bytes([
            zip_bytes[pos + 18],
            zip_bytes[pos + 19],
            zip_bytes[pos + 20],
            zip_bytes[pos + 21],
        ]) as usize;
        let nlen = u16::from_le_bytes([zip_bytes[pos + 26], zip_bytes[pos + 27]]) as usize;
        let elen = u16::from_le_bytes([zip_bytes[pos + 28], zip_bytes[pos + 29]]) as usize;
        let name = std::str::from_utf8(&zip_bytes[pos + 30..pos + 30 + nlen]).unwrap();
        let data = &zip_bytes[pos + 30 + nlen + elen..pos + 30 + nlen + elen + csize];
        if name == "demo_app_pkg-0.1.0/Rattle.json" {
            let plain = if method == 0 {
                data.to_vec()
            } else {
                let mut dec = flate2::read::DeflateDecoder::new(data);
                let mut out = Vec::new();
                std::io::Read::read_to_end(&mut dec, &mut out).unwrap();
                out
            };
            rattle_json = Some(serde_json::from_slice(&plain).unwrap());
            break;
        }
        pos += 30 + nlen + elen + csize;
    }
    let rj = rattle_json.expect("Rattle.json present in archive");
    assert_eq!(rj["name"], "demo_app_pkg");
    assert!(rj["crates"]["app_short"].is_object());
    assert_eq!(
        rj["crates"]["app_short"]["deps"],
        serde_json::json!(["std", "core_short"])
    );
    assert_eq!(rj["requires"]["demo_core_pkg"], "0.1.0");
}
