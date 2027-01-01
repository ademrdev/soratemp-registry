# crates/AGENTS.md — Rust deltas

Root `AGENTS.md` applies in full; this file adds only Rust-specific
deltas for `crates/` and `bins/`. Detail:
`docs/reference/architecture.md`.

## Layer rules

- `domain`: entities/values/events/errors/services/ports/repositories,
  one per file. Only dependency: `thiserror`. No serde derives, no
  clock/RNG/ID generation, no env, no logging subscriber.
- Port/repository traits in domain return `BoxFuture<'a, T>` (std-only
  alias from the domain root). No `async-trait`, no `async fn` in port
  traits, no tokio/futures types in port signatures.
- Port error types sit beside their traits (`domain/ports/`,
  `domain/repositories/`), separate from invariant errors in
  `domain/errors/`. `find_*` returns `Option`; `NotFound` is for
  must-exist writes. No `#[non_exhaustive]` on workspace-internal
  errors — exhaustiveness is the point.
- `application`: `use_cases/` + `dtos/` + actor + operational ports
  (migration/readiness — the documented exception). Depends on
  `domain` + `thiserror` only. `AppError` adds context; it is the only
  error driving adapters match on.
- `config`: env loading into typed structs, used only by `bins/`.
  Adapters receive typed values, never the config crate. Database
  backends insert their `DatabaseConfig` variant and loader arm at
  the Soratemp anchors in this crate.
- Adapters never depend on each other. Incoming: application+domain,
  no config, no outgoing. Outgoing: application+domain, driver errors
  mapped into port errors via free functions (orphan rule), ORM
  records private to the adapter.
- `infrastructure/outgoing/conformance` (`outgoing-conformance`):
  shared repository conformance suite outgoing adapters run as a
  dev-dependency; depends on domain only, never on a concrete adapter.
- `bins/`: wiring + config + tracing + runtime only. No transport
  types, no business logic; call adapter serve/run functions.

## Conventions

- Same snake_case operation name across route, use case and
  repository file (traceability). Plural folder names uniformly.
- Unit tests beside the file (`#[cfg(test)]`); integration tests in
  the crate's `tests/`. Fakes implement domain ports/repositories.
- Versions only in root `Cargo.toml` (`workspace = true` to inherit).
- Verify: `just check` and `just check-architecture`; single test:
  `cargo nextest run -p <crate> <test_name>`.
