# Run the API server (website binary; needs a database component).
dev-api:
    cargo run -p website

# Architecture gate: dependency allowlist + banned-pattern greps.
check-architecture:
    python3 scripts/check-architecture.py
