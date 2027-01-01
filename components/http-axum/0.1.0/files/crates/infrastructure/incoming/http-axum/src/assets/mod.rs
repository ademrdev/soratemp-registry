//! Static web asset serving: the `SvelteKit` build, embedded.
//!
//! The serving rules are pure logic over an [`AssetProvider`], so
//! they are unit-tested with a fake provider and no web build.
//! With the `embed-web` feature the provider is rust-embed over
//! `web/build`; without it, non-API paths 404 (API-only dev mode,
//! where Vite serves the frontend and proxies `/api`).
//!
//! Rules, in order:
//! 1. `/api/*` never falls back to static content.
//! 2. An exact file match wins, then `<path>.html`.
//! 3. The SPA shell (`200.html`) is served for the root path, and
//!    for `GET`/`HEAD` deep links that accept HTML (`text/html`,
//!    `text/*` or `*/*` with q > 0) whose last path segment has
//!    no `.` — a missing `app.js` is a 404, not HTML.
//! 4. `/_app/immutable/*` is cached immutably for a year;
//!    everything else is `no-cache` with an `ETag`, honouring
//!    `If-None-Match` with 304.
//! 5. Precompressed `.br`/`.gz` siblings (adapter-static
//!    `precompress`) are negotiated via `Accept-Encoding` q-values
//!    with `Vary: Accept-Encoding`. Compression middleware is
//!    never stacked on static files; it applies to the API only.

/// One static asset: its bytes and an opaque `ETag` token (without
/// surrounding quotes; the handler adds them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    /// The asset bytes.
    pub bytes: Vec<u8>,
    /// Opaque validator token, for example a content hash.
    pub etag: String,
}

/// Source of static assets, keyed by path without a leading slash
/// (for example `200.html` or `_app/immutable/entry/app.js`).
pub trait AssetProvider: Send + Sync {
    /// Returns the asset at `path`, or `None` when absent.
    fn get(&self, path: &str) -> Option<Asset>;
}

/// Provider with no assets: API-only mode without `embed-web`.
#[derive(Debug, Default)]
pub struct NoAssets;

impl AssetProvider for NoAssets {
    fn get(&self, _path: &str) -> Option<Asset> {
        None
    }
}

mod serve;

#[cfg(feature = "embed-web")]
pub(crate) mod embedded;

pub use serve::serve;
