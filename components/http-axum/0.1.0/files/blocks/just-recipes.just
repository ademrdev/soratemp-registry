# Regenerate the TypeScript API types from the Rust boundary DTOs (ts-rs).
# The generated files are committed under web/; CI fails if they drift.
gen-types:
    TS_RS_EXPORT_DIR="$PWD/web/src/lib/api/generated" cargo test -p incoming-http-axum export_bindings
