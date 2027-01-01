# Run the SvelteKit dev server; /api is proxied to the API on port 3000.
dev-web:
    cd web && pnpm dev

# Everything CI gates on the web side.
check-web:
    cd web && pnpm install --frozen-lockfile
    cd web && pnpm lint
    cd web && pnpm format:check
    cd web && pnpm check
    cd web && pnpm test
    cd web && pnpm build

# Production build: static web build embedded into the website binary.
build:
    cd web && pnpm install --frozen-lockfile && pnpm build
    cargo build --release -p website --features embed-web

# Serve the real production binary for Playwright: builds the web frontend,
# embeds it, migrates a throwaway SQLite database, then execs the website
# on 127.0.0.1:4174. Playwright's webServer runs this recipe. Assumes the
# sqlite-relora component (the default database wiring); with
# postgres-relora, point APP_DATABASE_KIND/DATABASE_URL at a throwaway
# PostgreSQL database instead.
e2e-serve:
    #!/usr/bin/env bash
    set -euo pipefail
    cd web && pnpm install --frozen-lockfile && pnpm build
    cd ..
    cargo build -p website --features embed-web -p cli
    tmp_dir="$(mktemp -d)"
    export APP_DATABASE_KIND=sqlite
    export APP_SQLITE_PATH="$tmp_dir/e2e.db"
    export APP_BIND_ADDR="127.0.0.1:4174"
    target_dir="${CARGO_TARGET_DIR:-target}"
    "$target_dir/debug/cli" migrate
    exec "$target_dir/debug/website"

# Run the Playwright end-to-end tests against the real website binary
# (embedded SPA + API + throwaway database). One-time browser install:
# cd web && pnpm exec playwright install chromium
e2e:
    cd web && pnpm test:e2e
