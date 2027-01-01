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
- `bins/website` — composition root.
- `web/` — SvelteKit frontend, if the sveltekit-web component is
  installed (run `pnpm install` in `web/` first).

The notes example is a removable vertical slice running through
domain, application, adapters and web. Replace it with your first
real feature; do not build on top of it.

## Run

```sh
cp .env.example .env   # adjust APP_DATABASE_KIND etc.
just dev-api           # website binary (API; needs a database component)
just check             # Rust gate + docs checks
just check-architecture
```

Migrations are explicit and forward-only and the website never
migrates on startup; it reports not-ready while migrations are
pending. There is no migrate command yet in this component set —
adapter tests and the migrator types apply migrations; wire a CLI
composition root when the project needs one.

## Licence

Proprietary by default: no licence file is generated. Add one
deliberately if the project is open source.
