# AGENTS.md — authoring the Soratemp registry

Rules for anyone (human or agent) adding or changing components here.
The binding schema is the Soratemp MVP contract
(`soratemp-design/mvp-contract.md` in the design workspace); this
file is the local, checkable summary.

## Non-negotiables

- **Published versions are immutable.** Never edit, rename or delete
  anything under `components/<id>/<version>/` once released — the
  engine verifies SHA-256 against `index.json` and compares old
  payloads on update. Fixes ship as a new version directory.
- **Declarative data only.** No component code execution, ever. A
  component is `component.toml` + `files/` payload; all behaviour is
  declared ops (copy, marker-block, toml-key, json-merge) and
  generators made of the same ops.
- **One skeleton owner per shared file.** Exactly one component
  copies a shared file (the skeleton, seeding its anchors); every
  other component touches it only via marker-block, toml-key or
  json-merge ops. `tools/build_index.py` rejects colliding copies.
- **Architecture-agnostic.** The engine knows components, options,
  dependencies, ops and capabilities — never layouts. Compatibility
  is `provides`/`requires` slot matching; architecture is a category
  (exclusive, required), not a hardcoded name. Adding a second
  architecture must need zero engine changes.
- **Honest components.** Descriptions state what is included, what
  the user must still run (for example `pnpm install`), and known
  gaps. Do not declare an option (such as `example = false`) unless
  every state it can produce actually compiles/works.

## Adding a component

1. Create `components/<id>/<version>/component.toml` and `files/`.
   Ids may contain `/` for categories that need it
   (`architecture/hexagonal`); manifest `id`/`version` must match
   the path exactly.
2. Declare `category` (known categories live in
   `tools/build_index.py`), `description`, `engine` range,
   `provides`/`requires` slots, and `depends_on` for anything whose
   anchors or files your ops touch — dependency order is what makes
   anchors exist when your blocks are inserted.
3. Marker ids are prefixed with the component id
   (`sqlite-relora:website-database-arm`) and unique per component.
   Anchors belong to the skeleton owner and are named for the slot
   they expose (`hexagonal:website-database-arms`, `ci-jobs`).
4. Ownership: `tool-owned` for config the tool may update,
   `handed-over` for source/docs the user owns after generation,
   `shared-structured` for skeletons carrying anchors.
5. Placeholders: `{{project_name}}`, `{{author}}`,
   `{{option:<name>}}`, `{{arg:<name>}}` only. GitHub Actions
   `${{ ... }}` expressions pass through verbatim.
6. Run `python3 tools/build_index.py`; commit the component and the
   regenerated `index.json` together.

## Adding a version

1. Copy the previous version directory to the new version; edit the
   copy. Keep everything not part of the change byte-identical —
   updates are proven against user edits outside marker blocks, and
   gratuitous churn turns into conflicts in generated projects.
2. Bump `version` in the manifest; update the description if the
   change is user-visible.
3. `python3 tools/build_index.py`, then verify by assembling a
   project with the real CLI (or a faithful simulator) and running
   its gates (`cargo check` at minimum for Rust components) before
   committing. Report commands actually run and their results.

## Verification

```sh
python3 tools/build_index.py           # validate + rebuild index.json
python3 tools/build_index.py --check   # fail if index.json is stale
```

Generated-project truth beats registry-side confidence: a component
set is only done when a generated project compiles and its checks
pass, including after `add`/`update` of the components that wire
into shared files.
