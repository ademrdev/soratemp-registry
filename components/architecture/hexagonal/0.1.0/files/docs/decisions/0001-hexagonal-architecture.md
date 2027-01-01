---
title: 0001. Hexagonal architecture
kind: adr
status: accepted
created: 2026-12-31
updated: 2027-01-01
---

# 0001. Hexagonal architecture

## Context

Projects built from this template mix domain logic with transports
(HTTP, CLI) and infrastructure (databases, later SMTP/S3/gRPC). When
those concerns entangle, components cannot be tested in isolation or
replaced without rewriting the core, and the same use case ends up
implemented once per transport.

## Decision

Hexagonal (ports-and-adapters) architecture:

- `crates/domain` — pure domain types and rules, no I/O or framework
  deps. Business ports and repositories live here and return the
  std-only `BoxFuture` alias; no `async-trait` anywhere.
- `crates/application` — use cases and operational ports (migration,
  readiness); depends on domain only. Commands carry an explicit
  actor identity.
- `crates/config` — environment loading into typed structs, used
  only by binaries. Adapters receive typed values, never config.
- `crates/infrastructure/incoming/<name>` and `.../outgoing/<name>` —
  adapters, named capability-implementation (`http-axum`,
  `sqlite-relora`, `postgres-relora`) with the direction kept in the
  package name (`incoming-http-axum`). Adapters never depend on each
  other or on `config`.
- `bins/<name>` — thin composition roots that wire config and
  adapters together. Only binaries read the environment.
- All dependency versions defined once in the root `Cargo.toml`.

KISS disciplines the architecture itself: no port, adapter or crate
unless it earns its place through testing, isolation or
replaceability.

## Consequences

- The application core is transport-independent; HTTP and CLI expose
  the same use cases, and a new transport is a new incoming adapter,
  not a rewrite.
- Adapters are replaceable side by side during a migration (the
  naming pattern exists for this).
- More crates and mapping code than a flat layout. Accepted: the
  mapping is where boundary validation and error translation belong
  anyway.
- Domain and application tests run without a database or server.
- `scripts/check-architecture.py` enforces the dependency direction
  in CI; fix the code, never weaken the check to pass.
