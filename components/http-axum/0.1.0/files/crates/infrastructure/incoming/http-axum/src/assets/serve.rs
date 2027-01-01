//! Static serving rules over an [`AssetProvider`](super::AssetProvider):
//! exact file, `<path>.html`, SPA shell, cache/ETag and
//! precompressed-sibling negotiation. See the module docs in
//! [`super`] for the rule list.

use axum::body::Body;
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::response::{IntoResponse as _, Response};

use super::{Asset, AssetProvider};
use crate::types::ProblemResponse;

/// Serves one static request, or a problem response when no rule
/// matches. `uri_path` is the raw (still percent-encoded) path.
pub fn serve(
    provider: &dyn AssetProvider,
    method: &Method,
    uri_path: &str,
    headers: &HeaderMap,
    correlation_id: String,
) -> Response {
    let Some(path) = normalise_path(uri_path) else {
        return ProblemResponse::not_found(correlation_id).into_response();
    };

    // Rule 1: the API namespace never serves static content.
    if path == "api" || path.starts_with("api/") {
        return ProblemResponse::not_found(correlation_id).into_response();
    }
    if method != Method::GET && method != Method::HEAD {
        return ProblemResponse::not_found(correlation_id).into_response();
    }

    // Rule 2: exact file, then `<path>.html`.
    let mut candidates: Vec<String> = Vec::new();
    if path.is_empty() {
        candidates.push("index.html".to_owned());
    } else {
        candidates.push(path.clone());
        candidates.push(format!("{path}.html"));
    }

    // Rule 3: SPA shell for HTML-accepting, extensionless paths.
    // The root path is the application entry point, so it always
    // falls back to the shell (adapter-static emits `200.html`,
    // not `index.html`, in SPA mode).
    let last_segment = path.rsplit('/').next().unwrap_or("");
    if path.is_empty() || (accepts_html(headers) && !last_segment.contains('.')) {
        candidates.push("200.html".to_owned());
    }

    for candidate in candidates {
        if let Some(asset) = provider.get(&candidate) {
            return respond(provider, &candidate, asset, method, headers);
        }
    }
    ProblemResponse::not_found(correlation_id).into_response()
}

/// Builds the response for a found asset: precompressed
/// negotiation, cache headers, ETag/304, and HEAD handling.
fn respond(
    provider: &dyn AssetProvider,
    path: &str,
    asset: Asset,
    method: &Method,
    headers: &HeaderMap,
) -> Response {
    // Rule 5: negotiate a precompressed sibling when the client
    // accepts it. The sibling has its own ETag; the content type
    // still comes from the original path.
    let (asset, encoding) = negotiate_encoding(provider, path, asset, headers);

    let etag = format!("\"{}\"", asset.etag.replace('"', ""));
    let cache_control = if path.starts_with("_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };

    // Rule 4: conditional request.
    if if_none_match_matches(headers, &etag) {
        return Response::builder()
            .status(StatusCode::NOT_MODIFIED)
            .header(header::ETAG, &etag)
            .header(header::CACHE_CONTROL, cache_control)
            .header(header::VARY, "Accept-Encoding")
            .header("x-content-type-options", "nosniff")
            .body(Body::empty())
            .unwrap_or_else(|_| empty_response(StatusCode::NOT_MODIFIED));
    }

    let content_type = mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string();
    let content_length = asset.bytes.len();
    let body = if method == Method::HEAD {
        Body::empty()
    } else {
        Body::from(asset.bytes)
    };

    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_LENGTH, content_length)
        .header(header::ETAG, &etag)
        .header(header::CACHE_CONTROL, cache_control)
        .header(header::VARY, "Accept-Encoding")
        .header("x-content-type-options", "nosniff");
    if let Some(encoding) = encoding {
        builder = builder.header(header::CONTENT_ENCODING, encoding);
    }
    builder
        .body(body)
        .unwrap_or_else(|_| empty_response(StatusCode::INTERNAL_SERVER_ERROR))
}

/// Picks the best precompressed sibling the client accepts,
/// honouring q-values (`br` preferred on ties). Falls back to the
/// identity asset when no accepted sibling exists.
fn negotiate_encoding(
    provider: &dyn AssetProvider,
    path: &str,
    asset: Asset,
    headers: &HeaderMap,
) -> (Asset, Option<&'static str>) {
    let Some(accept_encoding) = headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|value| value.to_str().ok())
    else {
        return (asset, None);
    };

    let mut options: Vec<(&'static str, &'static str, f32)> = vec![
        ("br", ".br", quality(accept_encoding, "br")),
        ("gzip", ".gz", quality(accept_encoding, "gzip")),
    ];
    options.retain(|(_, _, q)| *q > 0.0);
    // Highest q first; the stable sort keeps `br` ahead on ties.
    options.sort_by(|a, b| b.2.total_cmp(&a.2));

    for (encoding, suffix, _) in options {
        if let Some(compressed) = provider.get(&format!("{path}{suffix}")) {
            return (compressed, Some(encoding));
        }
    }
    (asset, None)
}

/// Whether an `Accept` header accepts HTML: an explicit
/// `text/html`, `text/*` or `*/*` media range with a q-value
/// above zero. An absent header does not count — deep links
/// without one are API-shaped requests and stay 404.
fn accepts_html(headers: &HeaderMap) -> bool {
    let Some(accept) = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()) else {
        return false;
    };
    accept.split(',').any(|entry| {
        let mut parts = entry.split(';');
        let media_range = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        if !matches!(media_range.as_str(), "text/html" | "text/*" | "*/*") {
            return false;
        }
        parts.all(|parameter| {
            parameter
                .trim()
                .strip_prefix("q=")
                .is_none_or(|value| value.trim().parse::<f32>().is_ok_and(|q| q > 0.0))
        })
    })
}

/// The q-value for one encoding in an `Accept-Encoding` header,
/// honouring `*` for unlisted encodings. Absent means 0.
fn quality(accept_encoding: &str, encoding: &str) -> f32 {
    let mut wildcard: Option<f32> = None;
    for entry in accept_encoding.split(',') {
        let mut parts = entry.split(';');
        let name = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        let mut q = 1.0_f32;
        for parameter in parts {
            if let Some(value) = parameter.trim().strip_prefix("q=") {
                q = value.trim().parse::<f32>().unwrap_or(0.0).clamp(0.0, 1.0);
            }
        }
        if name == encoding {
            return q;
        }
        if name == "*" {
            wildcard = Some(q);
        }
    }
    wildcard.unwrap_or(0.0)
}

/// Whether `If-None-Match` matches the current `ETag` (weak
/// comparison, `*` matches any current representation).
fn if_none_match_matches(headers: &HeaderMap, etag: &str) -> bool {
    let Some(value) = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    value.split(',').any(|candidate| {
        let candidate = candidate.trim();
        candidate == "*" || candidate.strip_prefix("W/").unwrap_or(candidate) == etag
    })
}

/// Percent-decodes and validates a request path, returning it
/// without a leading slash. Rejects traversal (`..`), backslashes
/// and invalid encodings: embedded assets are addressed by exact
/// key, so anything unusual is simply not found.
fn normalise_path(uri_path: &str) -> Option<String> {
    let raw = uri_path.strip_prefix('/').unwrap_or(uri_path);
    let bytes = raw.as_bytes();
    let mut decoded: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes.get(index) {
            Some(b'%') => {
                let high = bytes.get(index + 1).copied().and_then(hex_value)?;
                let low = bytes.get(index + 2).copied().and_then(hex_value)?;
                decoded.push(high * 16 + low);
                index += 3;
            }
            Some(byte) => {
                decoded.push(*byte);
                index += 1;
            }
            None => return None,
        }
    }
    let path = String::from_utf8(decoded).ok()?;
    if path.contains('\\') || path.split('/').any(|segment| segment == "..") {
        return None;
    }
    Some(path.trim_end_matches('/').to_owned())
}

/// One hex digit's value.
fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// A bare response with the given status; the panic-free fallback
/// if response building ever fails.
fn empty_response(status: StatusCode) -> Response {
    let mut response = Response::new(Body::empty());
    *response.status_mut() = status;
    response
}
