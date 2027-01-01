---
title: Architecture reference: crate map and dependency rules
kind: reference
status: accepted
created: 2026-12-31
updated: 2027-01-01
---

# Architecture reference: crate map and dependency rules

Hexagonal architecture: dependencies point inwards, the core knows
nothing about transports, databases or the environment. This page is
the map; `AGENTS.md` and `crates/AGENTS.md` are the rulebooks and
`scripts/check-architecture.py` is the enforcement. Decision:
[ADR 0001](../decisions/0001-hexagonal-architecture.md).

## Crate map

| Path | Package | Role |
| --- | --- | --- |
| `crates/domain` | `domain` | Entities, values, events, invariant errors, domain services, business ports + repositories (traits returning `BoxFuture`, error types beside traits). Only dependency: `thiserror`. |
| `crates/application` | `application` | Use cases (driving ports), DTOs, actor type, operational ports (migration/readiness), `AppError`. Depends on domain + `thiserror`. |
| `crates/config` | `config` | Env vars to typed structs, validated at startup. Used only by binaries. |
| `crates/infrastructure/outgoing/conformance` | `outgoing-conformance` | Test-support: shared repository conformance suite run by outgoing adapters (dev-dependency). Depends on domain only; never on a concrete adapter. |
| `crates/infrastructure/incoming/<name>` | `incoming-<name>` | Incoming adapters (for example `http-axum` from the http-axum component): boundary DTOs, transport errors, serve/run entry points. |
| `crates/infrastructure/outgoing/<name>` | `outgoing-<name>` | Outgoing adapters (for example `sqlite-relora`, `postgres-relora`): private records, migrations, repository implementations. |
| `bins/website` | `website` | Composition root: config, adapters, incoming serve function. Never migrates on startup. |
| `web/` | — | Optional SvelteKit static SPA (sveltekit-web component), embedded into `website` behind the `embed-web` feature. |
| `scripts/` | — | `check-architecture.py`, `check-docs.py` (stdlib only). |

Domain folders: `entities/ values/ events/ errors/ services/ ports/
repositories/`, one thing per file. Application: `use_cases/ dtos/`
plus actor and operational ports. Adapters group internals
(`middlewares/ routes/ types/` incoming; `repositories/ records/
migrations/` outgoing).

## Dependency rules

- `domain` depends on nothing but `thiserror`; no serde, env, clock,
  RNG or ID generation.
- `application` depends on `domain` only.
- Adapters depend on `domain` + `application`, never on each other
  and never on `config`.
- Bins depend on everything they wire; nothing depends on a bin.
- Generate a new adapter crate with `soratemp generate adapter`,
  then wire it in the composition root by hand.
