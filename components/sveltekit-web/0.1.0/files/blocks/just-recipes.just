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
