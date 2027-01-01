# AGENTS.md

Canonical instructions for anyone — human or agent — changing this
codebase. Detail lives in `docs/`; this file is the short, checkable
rulebook. The architecture component adds its own rules (for example
`crates/AGENTS.md` and `docs/decisions/0001-*.md`); read those too.

## Read first (in order; stop when you have enough)

1. This file.
2. `docs/README.md` — index; read only docs whose "read when" matches.
3. `docs/state/current.md` — handoff: done, in progress, next, gaps.
4. Nearest nested `AGENTS.md` for paths you edit.
5. Do not read all of `docs/` or the whole tree upfront.

## Non-negotiables

- All dependency versions are defined once in root `Cargo.toml`;
  member crates inherit with `workspace = true`.
- Only binaries read the environment, via `crates/config`. Adapters get
  typed settings values; the core never touches env, clock, RNG or ID
  generation — pass values in or define a port.
- Errors: `thiserror` typed errors in libraries, `anyhow` only in
  binaries. Driver errors never leak inwards. HTTP errors are RFC 9457
  `application/problem+json` with stable `code` and correlation ID.
- Migrations are explicit and forward-only. The website never migrates
  on startup; it reports not-ready while migrations are pending.
- Auth is a seam, not a system: use cases receive an explicit actor;
  one HTTP auth extractor point returns 401 problem+json. No
  sessions/JWTs bolted on the side.
- Never commit secrets. Never log secrets, tokens or personal data.

## The eight code-quality rules

1. **KISS** — simplest design that solves the actual problem; no port,
   adapter or crate unless it earns its place. A layer that only
   forwards calls gets deleted.
2. **YAGNI** — no speculative features, ports, adapters, config knobs
   or abstractions "for later".
3. **500-line limit** per source file (tests/generated excluded).
   Split into modules; never compress code to stay under it.
4. **Documentation** — every public API documented; decisions recorded
   in `docs/decisions/`; comments explain why, not what. Crate-level
   `//!` docs per crate; no per-crate READMEs.
5. **Tests** — everything that can meaningfully break, one behaviour
   per test, isolated and deterministic, happy path + boundaries +
   errors, serialisation round-trips, observable behaviour not
   implementation, no coverage-chasing duplication, property-based
   tests where invariants matter.
6. **Observability** — structured logs, traces and metrics where
   genuinely useful; health/readiness endpoints; correlation ID in
   logs and error responses; spans at boundaries, not every function.
7. **Production code never panics** — no `panic!`, `unwrap`, `expect`,
   `todo!`, `unimplemented!` or panicking indexing. Typed errors
   handled at the boundary. Tests are exempt.
8. **Strict Clippy** — `all` + `pedantic` + selected restriction
   lints; warnings are errors in CI. Exceptions are local
   `#[allow(...)]` with a written reason, never blanket disables.

## Commands (exact; from repository root)

```sh
just check            # Rust gate + docs checks
just check-docs       # frontmatter and links
just test             # Rust test suite (cargo nextest)
just audit            # cargo audit
just deny             # cargo deny check
```

Components add their own recipes (architecture, database, web) to the
`justfile`; run `just --list` for the full set. Local tooling:
`cargo install cargo-nextest cargo-audit cargo-deny`.

## Docs protocol

- Kinds: `docs/decisions/` (ADRs), `specs/NNNN-feature/`
  (spec/plan/tasks), `guides/`, `reference/`, `runbooks/`,
  `research/`, `state/current.md`, `templates/`. No `docs/memory/`.
- Same change: code + tests + docs. New doc = index line in
  `docs/README.md` + frontmatter (title, kind, status, created,
  updated). Decision = ADR before/with code; supersede, never
  silently edit an accepted ADR (typo/link fixes excepted).
- Rewrite `docs/state/current.md` at handoff (≤100 lines); history
  lives in git. Durable learnings go in the repo, not chat memory.

## Ask first / never

- Ask before: adding a dependency, a new crate/adapter/port, schema
  changes, public API breaks, licence changes, destructive or
  production actions, weakening any rule or check in this file.
- Conflicting or stale docs: stop and report the conflict; do not
  silently pick one. If a rule genuinely does not fit, change it
  here in the open, with the reason — never quietly weaken it.
- Report commands actually run and their results; never claim a gate
  passed that you did not run.
