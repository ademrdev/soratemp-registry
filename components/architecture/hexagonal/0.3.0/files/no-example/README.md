# {{project_name}}

A Rust application with hexagonal (ports-and-adapters) architecture,
generated with Soratemp without the example slice
(`architecture/hexagonal` option `example = false`): the domain and
application crates start empty apart from the operational ports
(migration/readiness), `Actor` and `AppError`. Components installed
are recorded in `soratemp.toml`; add more with
`soratemp add <component>`.

## Layout

- `crates/domain` — pure domain types, rules, business ports
  (empty modules to fill in).
- `crates/application` — use cases, DTOs, operational ports.
- `crates/config` — environment loading (binaries only).
- `crates/infrastructure/incoming/` — incoming adapters (HTTP, …).
- `crates/infrastructure/outgoing/` — outgoing adapters (databases, …).
- `bins/website` — website composition root.

## Scope of `example = false`

The current adapter components (`http-axum`, `sqlite-relora`,
`postgres-relora`, `cli-clap`, `sveltekit-web`) implement the notes
example slice and assume its domain/application types exist, so they
do not compile against this empty core. With `example = false`, use
`architecture/hexagonal` + `quality` and write your own first
vertical slice (domain types, use cases, then adapters — the
`adapter` generator scaffolds an empty adapter crate). If you want
the wired-up example stack instead, regenerate with the default
`example = true` and replace the slice.

## Run

```sh
just check             # Rust gate + docs checks
just check-architecture
cargo run -p website   # loads config, then exits naming the missing
                       # database adapter until you wire one in
```

## Licence

Proprietary by default: no licence file is generated. Add one
deliberately if the project is open source.
