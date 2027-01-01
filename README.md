# Soratemp registry

The external component registry for
[Soratemp](https://github.com/ademrdev/soratemp): static
files only — an `index.json` plus versioned, declarative components
that the Soratemp CLI composes into a project. No server, no code
execution: a component is a `component.toml` manifest declaring file
operations (copy, marker-block, toml-key, json-merge) over a `files/`
payload, and every file is SHA-256 checksummed in the index.

## Try it

This is the CLI's default registry, so no flag is needed
(`--registry file:///path/to/soratemp-registry` uses a local checkout
instead):

```sh
soratemp init my-app \
  --architecture architecture/hexagonal \
  --add quality@0.1.0 --add http-axum --add sqlite-relora --add sveltekit-web
cd my-app
cp .env.example .env
just migrate        # apply database migrations (cli binary)
just dev-api        # API on 127.0.0.1:3000
cd web && pnpm install && pnpm dev   # frontend, /api proxied
```

Later, in the generated project:

```sh
soratemp add postgres-relora   # wires a second database backend in
soratemp check                 # are newer component versions available?
soratemp update quality        # apply one, preserving your edits
soratemp generate adapter email-lettre outgoing
```

## Components

| Id | Category | What it gives you |
| --- | --- | --- |
| `quality` | quality | CI + justfile skeletons with anchors, cargo-deny/clippy/toolchain config, `AGENTS.md`, `docs/` skeleton, docs checker. 0.2.0 adds a typos spell-check job + recipe. |
| `architecture/hexagonal` | architecture | Domain/application/config crates, website composition root, notes example slice in the core (0.3.0: option `example`, default `true`; `false` = empty core, see below), ADR 0001, architecture checker, `generate adapter`. Provides the adapter/config/composition-root slots other components wire into. |
| `http-axum` | http | Axum incoming adapter: notes JSON API, health/readiness, RFC 9457 problem+json, auth seam, ts-rs types, embedded static serving. |
| `cli-clap` | cli | Clap CLI incoming adapter + `cli` composition-root binary: `migrate`, `migrate status`, `seed`, notes commands; `just migrate`/`migrate-status`/`seed` recipes. Database components depend on it and wire their arm in, so you rarely add it by hand. |
| `sqlite-relora` | database | SQLite outgoing adapter (Relora): repository, migrations, conformance tests; default backend, no external service. Pulls in `cli-clap` (0.2.0) so migrations are runnable. |
| `postgres-relora` | database | PostgreSQL outgoing adapter (Relora): repository, migrations, CI database job. Coexists with SQLite; `APP_DATABASE_KIND` selects. Pulls in `cli-clap` (0.2.0) so migrations are runnable. 0.3.0: `APP_DATABASE_KIND=postgres` is active in `.env.example` (`DATABASE_URL` stays a commented secret placeholder), so a Postgres-only project only needs `DATABASE_URL` set in `.env`; in a SQLite+Postgres project both backends declare the variable and the first declaration wins (dotenvy), so adding Postgres to a SQLite-first project does not flip the default — keep only the wanted line in `.env`. |
| `sveltekit-web` | web | SvelteKit static SPA in `web/` over the typed API client; Playwright e2e against the real binary (`just e2e`, CI job). 0.2.0: option `ui` (`shadcn` default, or `plain` hand-written CSS with no component library). Run `pnpm install` in `web/` after generating. |

The notes example is one vertical slice split honestly across the
architecture, HTTP, database and web components: replace it with your
first real feature; do not build on top of it. Since
`architecture/hexagonal` 0.3.0 you can also start without it:
`--option architecture/hexagonal.example=false` generates an empty
core (operational ports, `Actor`, generic `AppError`) that compiles
clean with `quality`. Scope limit: the HTTP, database, CLI and web
components implement the notes slice and assume its types exist, so
`example = false` is for hexagonal+quality plus your own first
slice, not for those adapters.

Migrations are explicit: `just migrate` (the `cli` binary) applies
them and the website never migrates on startup; it reports
not-ready while migrations are pending. `just e2e` runs the
Playwright suite against the real website binary (embedded SPA,
throwaway SQLite database; one-time `pnpm exec playwright install
chromium` in `web/`).

## How composition works

Every shared file has exactly one skeleton owner. Other components
touch it only through declared operations:

- **marker-block** — insert/replace a delimited block at an anchor
  line the skeleton seeds (CI jobs, justfile recipes, Rust wiring
  arms, `.env.example` entries). Your edits outside blocks survive
  updates; edits inside a block conflict instead of being clobbered.
- **toml-key** — append to arrays (`workspace.members`) or set keys
  (dependency pins) in `Cargo.toml` files.
- **copy** — whole files/trees, `tool-owned` (updated, conflicts on
  your edits), `handed-over` (yours after generation, never updated)
  or `shared-structured` (skeletons carrying anchors).

Compatibility is capability matching, not hardcoded architecture
names: components declare `provides`/`requires` slots (for example
`slot:incoming-adapter`), and the architecture category is exclusive
and required — exactly one architecture per project.

## Authoring

See `AGENTS.md`. Short version: published versions are immutable,
add a new version directory, run `python3 tools/build_index.py`,
commit the regenerated `index.json` with it.

## Licence

MIT — see [LICENSE](LICENSE). Components copied into a generated
project become part of that project under the same terms.
