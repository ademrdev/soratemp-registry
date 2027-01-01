//! Router-level tests: the API contract and static rules,
//! exercised through real HTTP requests against fakes.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use application::{NotesUseCases, ReadinessCheck, ReadinessError};
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use domain::{BoxFuture, NewNote, Note, NoteId, NoteRepository, RepositoryError};
use incoming_http_axum::assets::{Asset, AssetProvider};
use incoming_http_axum::{PublicConfig, router, router_with_assets};
use tower::ServiceExt as _;

/// In-memory fake repository.
#[derive(Debug, Default)]
struct FakeRepository {
    notes: Mutex<Vec<Note>>,
}

// Explicit lifetimes mirror the port trait signatures.
#[allow(clippy::elidable_lifetime_names)]
impl NoteRepository for FakeRepository {
    fn create_note<'a>(&'a self, input: NewNote) -> BoxFuture<'a, Result<Note, RepositoryError>> {
        Box::pin(async move {
            let mut notes = self.notes.lock().unwrap();
            let id = i64::try_from(notes.len()).unwrap() + 1;
            let note = Note {
                id: NoteId::new(id).unwrap(),
                title: input.title,
                body: input.body,
                created_at_unix: 1_700_000_000 + id,
                updated_at_unix: 1_700_000_000 + id,
            };
            notes.push(note.clone());
            Ok(note)
        })
    }

    fn list_notes<'a>(&'a self) -> BoxFuture<'a, Result<Vec<Note>, RepositoryError>> {
        Box::pin(async move {
            let mut notes = self.notes.lock().unwrap().clone();
            notes.sort_by_key(|note| std::cmp::Reverse(note.id.get()));
            Ok(notes)
        })
    }

    fn get_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<Option<Note>, RepositoryError>> {
        Box::pin(async move {
            Ok(self
                .notes
                .lock()
                .unwrap()
                .iter()
                .find(|note| note.id == id)
                .cloned())
        })
    }

    fn update_note<'a>(
        &'a self,
        id: NoteId,
        input: NewNote,
    ) -> BoxFuture<'a, Result<Note, RepositoryError>> {
        Box::pin(async move {
            let mut notes = self.notes.lock().unwrap();
            let note = notes
                .iter_mut()
                .find(|note| note.id == id)
                .ok_or(RepositoryError::NotFound)?;
            note.title = input.title;
            note.body = input.body;
            Ok(note.clone())
        })
    }

    fn delete_note<'a>(&'a self, id: NoteId) -> BoxFuture<'a, Result<bool, RepositoryError>> {
        Box::pin(async move {
            let mut notes = self.notes.lock().unwrap();
            let before = notes.len();
            notes.retain(|note| note.id != id);
            Ok(notes.len() != before)
        })
    }
}

/// Readiness fake with a fixed answer.
#[derive(Debug)]
struct FakeReadiness(bool);

// Explicit lifetimes mirror the port trait signatures.
#[allow(clippy::elidable_lifetime_names)]
impl ReadinessCheck for FakeReadiness {
    fn check_readiness<'a>(&'a self) -> BoxFuture<'a, Result<(), ReadinessError>> {
        Box::pin(async move {
            if self.0 {
                Ok(())
            } else {
                Err(ReadinessError::MigrationsPending)
            }
        })
    }
}

/// Asset provider fake over a map.
#[derive(Debug, Default)]
struct FakeAssets(HashMap<String, Asset>);

impl FakeAssets {
    fn with(entries: &[(&str, &str, &str)]) -> Self {
        Self(
            entries
                .iter()
                .map(|(path, body, etag)| {
                    (
                        (*path).to_owned(),
                        Asset {
                            bytes: body.as_bytes().to_vec(),
                            etag: (*etag).to_owned(),
                        },
                    )
                })
                .collect(),
        )
    }
}

impl AssetProvider for FakeAssets {
    fn get(&self, path: &str) -> Option<Asset> {
        self.0.get(path).cloned()
    }
}

fn public_config() -> PublicConfig {
    PublicConfig::new("test-app", "test")
}

fn test_router() -> Router {
    router(
        Arc::new(NotesUseCases::new(FakeRepository::default())),
        public_config(),
        Arc::new(FakeReadiness(true)),
    )
}

fn router_with_fake_assets(assets: FakeAssets) -> Router {
    router_with_assets(
        Arc::new(NotesUseCases::new(FakeRepository::default())),
        public_config(),
        Arc::new(FakeReadiness(true)),
        Arc::new(assets),
    )
}

async fn send(
    router: Router,
    request: Request<Body>,
) -> (StatusCode, axum::http::HeaderMap, String) {
    let response: Response = router.oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, headers, String::from_utf8(bytes.to_vec()).unwrap())
}

fn get(path: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(path)
        .body(Body::empty())
        .unwrap()
}

fn json_request(method: &str, path: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap()
}

#[tokio::test]
async fn crud_flow_over_http() {
    let router = test_router();

    let (status, headers, body) = send(
        router.clone(),
        json_request("POST", "/api/notes", r#"{"title":"First","body":"Hello"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(headers[header::LOCATION], "/api/notes/1");
    let created: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(created["id"], "1");
    assert_eq!(created["title"], "First");

    let (status, _, body) = send(router.clone(), get("/api/notes")).await;
    assert_eq!(status, StatusCode::OK);
    let listed: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(listed.as_array().unwrap().len(), 1);

    let (status, _, body) = send(
        router.clone(),
        json_request("PUT", "/api/notes/1", r#"{"title":"Renamed","body":""}"#),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let updated: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(updated["title"], "Renamed");

    let (status, _, _) = send(
        router.clone(),
        Request::builder()
            .method("DELETE")
            .uri("/api/notes/1")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, headers, body) = send(router, get("/api/notes/1")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    let problem: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(problem["code"], "not_found");
    assert_eq!(problem["status"], 404);
}

#[tokio::test]
async fn validation_failure_is_422_with_all_field_errors() {
    let router = test_router();
    let long_body = "a".repeat(10_001);
    // Built via serde_json (not a format string) so the literal braces
    // are never mistaken for cargo-generate liquid placeholders.
    let payload = serde_json::json!({ "title": "  ", "body": long_body }).to_string();
    let (status, headers, body) = send(router, json_request("POST", "/api/notes", &payload)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    let problem: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(problem["code"], "validation_failed");
    assert_eq!(problem["type"], "about:blank");
    let errors = problem["errors"].as_array().unwrap();
    assert_eq!(errors.len(), 2, "title and body both reported: {body}");
    assert_eq!(errors[0]["field"], "title");
    assert_eq!(errors[1]["field"], "body");
    assert!(
        problem["correlation_id"]
            .as_str()
            .is_some_and(|id| !id.is_empty())
    );
}

#[tokio::test]
async fn malformed_json_is_400_problem() {
    let (status, _, body) = send(
        test_router(),
        json_request("POST", "/api/notes", "{not json"),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let problem: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(problem["code"], "bad_request");
}

#[tokio::test]
async fn unknown_api_path_is_json_404_never_html() {
    let router = router_with_fake_assets(FakeAssets::with(&[(
        "200.html",
        "<html>shell</html>",
        "shell-etag",
    )]));
    let request = Request::builder()
        .method("GET")
        .uri("/api/does-not-exist")
        .header(header::ACCEPT, "text/html")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send(router, request).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
    let problem: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(problem["code"], "not_found");
}

#[tokio::test]
async fn correlation_id_is_echoed_and_generated() {
    let router = test_router();

    let request = Request::builder()
        .method("GET")
        .uri("/api/notes/999")
        .header("x-correlation-id", "test-correlation-1")
        .body(Body::empty())
        .unwrap();
    let (_, headers, body) = send(router.clone(), request).await;
    assert_eq!(headers["x-correlation-id"], "test-correlation-1");
    let problem: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(problem["correlation_id"], "test-correlation-1");

    let (_, headers, _) = send(router, get("/health")).await;
    let generated = headers["x-correlation-id"].to_str().unwrap();
    assert!(uuid::Uuid::parse_str(generated).is_ok(), "{generated}");
}

#[tokio::test]
async fn health_ready_and_config() {
    let router = test_router();

    let (status, _, body) = send(router.clone(), get("/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ok"}"#);

    let (status, _, body) = send(router.clone(), get("/ready")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, r#"{"status":"ready"}"#);

    let (status, headers, body) = send(router, get("/api/config")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CACHE_CONTROL], "no-cache");
    let config: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(config["app_name"], "test-app");
    assert_eq!(config["environment"], "test");
}

#[tokio::test]
async fn not_ready_is_503_problem() {
    let router = router(
        Arc::new(NotesUseCases::new(FakeRepository::default())),
        public_config(),
        Arc::new(FakeReadiness(false)),
    );
    let (status, _, body) = send(router, get("/ready")).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    let problem: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(problem["code"], "not_ready");
}

fn spa_assets() -> FakeAssets {
    FakeAssets::with(&[
        ("200.html", "<html>shell</html>", "shell-etag"),
        (
            "_app/immutable/entry/app.abc123.js",
            "console.log(1)",
            "immutable-etag",
        ),
        ("favicon.svg", "<svg/>", "favicon-etag"),
        ("app.js", "plain-js", "app-etag"),
        ("app.js.br", "brotli-bytes", "app-br-etag"),
        ("app.js.gz", "gzip-bytes", "app-gz-etag"),
    ])
}

#[tokio::test]
async fn spa_fallback_serves_shell_for_html_deep_links() {
    let router = router_with_fake_assets(spa_assets());
    let request = Request::builder()
        .method("GET")
        .uri("/notes/42/edit")
        .header(header::ACCEPT, "text/html,application/xhtml+xml")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send(router, request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "<html>shell</html>");
    assert_eq!(headers[header::CACHE_CONTROL], "no-cache");
    assert_eq!(headers[header::ETAG], "\"shell-etag\"");
    assert_eq!(headers["x-content-type-options"], "nosniff");
}

#[tokio::test]
async fn missing_asset_with_extension_is_404_not_shell() {
    let router = router_with_fake_assets(spa_assets());
    let request = Request::builder()
        .method("GET")
        .uri("/missing.js")
        .header(header::ACCEPT, "text/html")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = send(router, request).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
}

#[tokio::test]
async fn deep_link_without_html_accept_is_404() {
    let (status, _, _) = send(router_with_fake_assets(spa_assets()), get("/notes/42")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn root_serves_shell_without_accept_header() {
    let (status, headers, body) = send(router_with_fake_assets(spa_assets()), get("/")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CONTENT_TYPE], "text/html");
    assert_eq!(body, "<html>shell</html>");
}

#[tokio::test]
async fn deep_link_with_wildcard_accept_serves_shell() {
    let request = Request::builder()
        .method("GET")
        .uri("/notes/42")
        .header(header::ACCEPT, "*/*")
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = send(router_with_fake_assets(spa_assets()), request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "<html>shell</html>");
}

#[tokio::test]
async fn deep_link_with_html_refused_is_404() {
    let request = Request::builder()
        .method("GET")
        .uri("/notes/42")
        .header(header::ACCEPT, "text/html;q=0, application/json")
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = send(router_with_fake_assets(spa_assets()), request).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn immutable_assets_are_cached_forever() {
    let (status, headers, body) = send(
        router_with_fake_assets(spa_assets()),
        get("/_app/immutable/entry/app.abc123.js"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "console.log(1)");
    assert_eq!(
        headers[header::CACHE_CONTROL],
        "public, max-age=31536000, immutable"
    );
}

#[tokio::test]
async fn etag_conditional_request_is_304() {
    let request = Request::builder()
        .method("GET")
        .uri("/favicon.svg")
        .header(header::IF_NONE_MATCH, "\"favicon-etag\"")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send(router_with_fake_assets(spa_assets()), request).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert_eq!(headers[header::ETAG], "\"favicon-etag\"");
    assert_eq!(body, "");
}

#[tokio::test]
async fn precompressed_brotli_is_negotiated() {
    let request = Request::builder()
        .method("GET")
        .uri("/app.js")
        .header(header::ACCEPT_ENCODING, "gzip, br")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send(router_with_fake_assets(spa_assets()), request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "brotli-bytes");
    assert_eq!(headers[header::CONTENT_ENCODING], "br");
    assert_eq!(headers[header::VARY], "Accept-Encoding");
    assert_eq!(headers[header::ETAG], "\"app-br-etag\"");
}

#[tokio::test]
async fn precompressed_q_values_are_honoured() {
    // br explicitly refused, gzip accepted: gzip must win.
    let request = Request::builder()
        .method("GET")
        .uri("/app.js")
        .header(header::ACCEPT_ENCODING, "br;q=0, gzip;q=0.5")
        .body(Body::empty())
        .unwrap();
    let (_, headers, body) = send(router_with_fake_assets(spa_assets()), request).await;
    assert_eq!(body, "gzip-bytes");
    assert_eq!(headers[header::CONTENT_ENCODING], "gzip");
}

#[tokio::test]
async fn head_request_has_headers_but_no_body() {
    let request = Request::builder()
        .method("HEAD")
        .uri("/favicon.svg")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send(router_with_fake_assets(spa_assets()), request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "");
    assert_eq!(headers[header::CONTENT_LENGTH], "6");
}

#[tokio::test]
async fn api_only_mode_404s_non_api_paths() {
    // Default router without embed-web: no assets at all.
    let request = Request::builder()
        .method("GET")
        .uri("/notes")
        .header(header::ACCEPT, "text/html")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = send(test_router(), request).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(headers[header::CONTENT_TYPE], "application/problem+json");
}
