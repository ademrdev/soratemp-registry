# web/AGENTS.md — SvelteKit deltas

Root `AGENTS.md` applies in full; this file adds only web-specific
deltas for `web/`. Detail: `docs/guides/shadcn-svelte.md`.

## Structure

- Feature-grouped: `src/lib/features/<feature>/` holds that feature's
  components, api calls and types. Routes in `src/routes/` stay thin:
  compose feature components, no data-loading/state logic inline.
- Shared UI primitives: `src/lib/components/ui/` (shadcn-svelte).
  Shared layout components are separate from ui primitives.
- API access only through the typed fetch wrapper over generated
  types in `src/lib/api/generated/` (ts-rs; `just gen-types` from the
  root). Never hand-edit generated files, never call `fetch` ad hoc
  in components, all paths relative (`/api/...`, no CORS).
- Runtime config comes from `GET /api/config`; static build-time
  variables cannot vary per deployment. No secrets in the frontend.

## shadcn-svelte

- Components are installed with the shadcn-svelte CLI, never
  hand-written imitations: a template user must be able to add the
  next component and get a consistent result.
- SvelteKit 3 caveats (see guide): pass explicit `#lib` alias flags,
  run `svelte-kit sync` before `add`, verify `components.json`
  aliases after init, keep `tailwind-variants` pinned as documented.
- Only install components actually used (minimal set, YAGNI).

## Conventions

- pnpm only, pinned via `packageManager`, frozen-lockfile installs.
  ESLint + Prettier (Svelte/Tailwind plugins), strict TypeScript.
- No `any` to silence svelte-check; fix the type or the DTO.
- Auth checks in the frontend are UX, never security; the API
  enforces. Never store tokens in localStorage/sessionStorage.
- Verify: `just check-web` from the root; single test:
  `pnpm vitest run <path>`; e2e: `just e2e` from the root.
