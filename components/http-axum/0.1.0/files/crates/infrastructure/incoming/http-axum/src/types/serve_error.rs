//! `ServeError`: failure to bind or run the HTTP server.

use std::net::SocketAddr;

use thiserror::Error;

/// The HTTP server could not start or stopped with an error.
/// Returned to the composition root, which owns the process
/// exit code.
#[derive(Debug, Error)]
pub enum ServeError {
    /// The bind address could not be bound.
    #[error("could not bind {addr}: {source}")]
    Bind {
        /// The address that could not be bound.
        addr: SocketAddr,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// The server stopped with an I/O error.
    #[error("HTTP server failed: {0}")]
    Serve(#[from] std::io::Error),
}
