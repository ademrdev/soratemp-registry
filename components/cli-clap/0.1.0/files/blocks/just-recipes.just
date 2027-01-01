# Apply pending database migrations. Explicit, never automatic: the website
# binary only reports not-ready when migrations are pending.
migrate:
    cargo run -p cli -- migrate

# Show applied vs pending migrations.
migrate-status:
    cargo run -p cli -- migrate status

# Seed development data. Development only; never run in production.
seed:
    cargo run -p cli -- seed
