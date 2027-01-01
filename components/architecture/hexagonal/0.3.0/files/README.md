# {{project_name}}

A Rust application with hexagonal (ports-and-adapters) architecture,
generated with Soratemp. Components installed are recorded in
`soratemp.toml`; add more with `soratemp add <component>`.

## Layout

- `crates/domain` — pure domain types, rules, business ports.
- `crates/application` — use cases, DTOs, operational ports.
- `crates/config` — environment loading (binaries only).
- `crates/infrastructure/incoming/` — incoming adapters (HTTP, …).
- `crates/infrastructure/outgoing/` — outgoing adapters (databases, …).
- `bins/website` — website composition root.
- `bins/cli` — CLI composition root (migrate/seed/notes), if the
  cli-clap component is installed; database components pull it in.
- `web/` — SvelteKit frontend, if the sveltekit-web component is
  installed (run `pnpm install` in `web/` first).

The notes example is a removable vertical slice running through
domain, application, adapters and web. Replace it with your first
real feature; do not build on top of it.

## Run

```sh
cp .env.example .env   # adjust APP_DATABASE_KIND etc.
just migrate           # apply database migrations (cli binary)
just dev-api           # website binary (API; needs a database component)
just check             # Rust gate + docs checks
just check-architecture
```

Migrations are explicit and forward-only: `just migrate` (the cli
binary from the cli-clap component, which database components pull
in) applies them, `just migrate-status` reports applied vs pending,
and `just seed` inserts development sample data. The website never
migrates on startup; it reports not-ready while migrations are
pending.

## Licence

Proprietary by default: no licence file is generated. Add one
deliberately if the project is open source.
