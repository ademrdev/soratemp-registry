# Rust gate plus docs checks (requires cargo-nextest).
check: check-docs
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo nextest run --workspace
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Docs gate: frontmatter and links.
check-docs:
    python3 scripts/check-docs.py

# Run the Rust test suite.
test:
    cargo nextest run --workspace

# Format all Rust code.
fmt:
    cargo fmt --all

# Check dependencies against the RustSec advisory database.
audit:
    cargo audit

# Check licences, bans and sources against deny.toml.
deny:
    cargo deny check

# Spell-check the repository (requires typos-cli).
typos:
    typos
