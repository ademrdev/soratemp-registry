# web/AGENTS.md — SvelteKit deltas

Root `AGENTS.md` applies in full; this file adds only web-specific
deltas for `web/`. Detail: `docs/guides/shadcn-svelte.md`.

## Structure

- Feature-grouped: `src/lib/features/<feature>/` holds that feature's
  components, api calls and types. Routes in `src/routes/` stay thin:
  compose feature components, no data-loading/state logic inline.
- No component library (ui = "plain"): semantic classes in
  `src/app.css`, native elements in components. Shared layout
  components live in `src/lib/components/layout/`.
- API access only through the typed fetch wrapper over generated
  types in `src/lib/api/generated/` (ts-rs; `just gen-types` from the
  root). Never hand-edit generated files, never call `fetch` ad hoc
  in components, all paths relative (`/api/...`, no CORS).
- Runtime config comes from `GET /api/config`; static build-time
  variables cannot vary per deployment. No secrets in the frontend.

## Plain CSS

- Styling is hand-written CSS in `src/app.css` (design tokens as
  variables, semantic classes). No Tailwind, no shadcn-svelte, no
  icon library; add a class there rather than inline styles.
- Only add a UI dependency deliberately, with the same care as any
  other dependency.

## Conventions

- pnpm only, pinned via `packageManager`, frozen-lockfile installs.
  ESLint + Prettier (Svelte plugin), strict TypeScript.
- No `any` to silence svelte-check; fix the type or the DTO.
- Auth checks in the frontend are UX, never security; the API
  enforces. Never store tokens in localStorage/sessionStorage.
- Verify: `just check-web` from the root; single test:
  `pnpm vitest run <path>`; e2e: `just e2e` from the root.
