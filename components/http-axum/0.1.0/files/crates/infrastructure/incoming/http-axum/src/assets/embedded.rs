//! The `embed-web` asset provider: the `SvelteKit` static build,
//! embedded into the binary with rust-embed.
//!
//! The folder path is relative to this crate's manifest directory:
//! `crates/infrastructure/incoming/http-axum` up four levels is
//! the repository root, so `../../../../web/build` is the
//! adapter-static output. The feature is off by default so
//! backend development and tests never require a web build.

use rust_embed::RustEmbed;

use super::{Asset, AssetProvider};

/// The embedded `web/build` directory.
#[derive(RustEmbed)]
#[folder = "../../../../web/build"]
struct WebAssets;

/// Serves assets from the embedded web build. `ETag`s come from
/// rust-embed's content hash, so they change exactly when the
/// file content changes.
#[derive(Debug, Default)]
pub struct EmbeddedAssets;

impl AssetProvider for EmbeddedAssets {
    fn get(&self, path: &str) -> Option<Asset> {
        WebAssets::get(path).map(|file| Asset {
            bytes: file.data.into_owned(),
            etag: hex(&file.metadata.sha256_hash()),
        })
    }
}

/// Lowercase hex encoding for the content hash.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        // Writing to a String cannot fail.
        let _ = write!(out, "{byte:02x}");
    }
    out
}
