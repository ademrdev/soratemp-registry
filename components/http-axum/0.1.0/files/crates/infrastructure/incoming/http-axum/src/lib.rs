//! HTTP incoming adapter, built on Axum.
//!
//! # Purpose
//!
//! The JSON API (`/api/notes`, `/api/config`), health and
//! readiness endpoints, RFC 9457 problem+json errors with
//! stable codes and correlation IDs, and — behind the
//! `embed-web` feature — the embedded `SvelteKit` static
//! build, so the website binary deploys as a single file.
//! Internals are grouped one thing per file: `middlewares/`
//! (correlation, auth seam), `routes/notes/` and
//! `routes/system/` (one file per operation), `types/` (wire
//! DTOs, the problem type, extractors, state), `assets/`
//! (static serving rules and the embedded provider).
//! TypeScript types are generated from the DTOs in [`types`]
//! with ts-rs.
//!
//! Cross-cutting behaviour:
//! - Every request carries a correlation ID (see
//!   [`middlewares`]), echoed in the response header, present
//!   in problem bodies, and attached to the request tracing
//!   span.
//! - Errors are logged once at this boundary; internal
//!   errors return a generic detail (see [`types::ProblemResponse`]).
//! - Compression middleware applies to the API only; static
//!   files use precompressed siblings (see [`assets`]).
//! - Authentication is a seam, not a system: the single
//!   extractor point is documented in
//!   `middlewares::auth`.
//!
//! # Boundaries
//!
//! Depends on `application` and `domain` only — never on
//! `config` or an outgoing adapter. It opens no database and
//! reads no environment; the composition root passes typed
//! values ([`PublicConfig`]) and wired use cases into
//! [`serve`] or [`router`]. Bins contain no Axum types.
//!
//! # Removal
//!
//! The notes routes and DTOs are part of the removable
//! example slice. Health/readiness, problem responses,
//! correlation IDs, the auth seam and static serving are
//! template infrastructure.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod assets;
pub mod middlewares;
pub mod routes;
pub mod types;

use std::net::SocketAddr;
use std::sync::Arc;

use application::{NotesUseCases, ReadinessCheck};
use axum::Router;
use domain::NoteRepository;

use assets::AssetProvider;
#[cfg(not(feature = "embed-web"))]
use assets::NoAssets;
use types::AppState;

pub use types::{PublicConfig, ServeError};

/// Serves the HTTP API and embedded web build on
/// `bind_addr` until Ctrl-C or SIGTERM, draining connections
/// gracefully. This is the entry point the website binary
/// calls; the binary itself holds no Axum types.
///
/// # Errors
///
/// Returns [`ServeError::Bind`] when the address cannot be
/// bound, or [`ServeError::Serve`] when the server stops
/// with an I/O error.
pub async fn serve<R: NoteRepository + 'static>(
    bind_addr: SocketAddr,
    use_cases: Arc<NotesUseCases<R>>,
    public_config: PublicConfig,
    readiness: Arc<dyn ReadinessCheck>,
) -> Result<(), ServeError> {
    let router = router(use_cases, public_config, readiness);
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .map_err(|source| ServeError::Bind {
            addr: bind_addr,
            source,
        })?;
    tracing::info!(%bind_addr, "listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(ServeError::Serve)
}

/// Builds the full HTTP router: API, health/readiness, and
/// the static fallback (embedded web build with `embed-web`,
/// API-only 404s without it).
pub fn router<R: NoteRepository + 'static>(
    use_cases: Arc<NotesUseCases<R>>,
    public_config: PublicConfig,
    readiness: Arc<dyn ReadinessCheck>,
) -> Router {
    router_with_assets(use_cases, public_config, readiness, default_assets())
}

/// Builds the router with an explicit asset provider. The
/// website binary uses [`serve`]/[`router`]; this entry
/// point exists so static serving rules are testable with a
/// fake provider.
pub fn router_with_assets<R: NoteRepository + 'static>(
    use_cases: Arc<NotesUseCases<R>>,
    public_config: PublicConfig,
    readiness: Arc<dyn ReadinessCheck>,
    assets: Arc<dyn AssetProvider>,
) -> Router {
    routes::router(AppState {
        use_cases,
        public_config,
        readiness,
        assets,
    })
}

/// The asset provider selected by the `embed-web` feature.
fn default_assets() -> Arc<dyn AssetProvider> {
    #[cfg(feature = "embed-web")]
    {
        Arc::new(assets::embedded::EmbeddedAssets)
    }
    #[cfg(not(feature = "embed-web"))]
    {
        Arc::new(NoAssets)
    }
}

/// Resolves on Ctrl-C or (on Unix) SIGTERM, so platforms
/// that stop containers with SIGTERM get a clean drain.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "could not listen for Ctrl-C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "could not listen for SIGTERM");
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received, draining connections");
}
