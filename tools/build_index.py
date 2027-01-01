#!/usr/bin/env python3
"""Validate Soratemp registry components and (re)build index.json.

Stdlib only (tomllib, Python 3.11+). Run from anywhere:

    python3 tools/build_index.py           # validate + write index.json
    python3 tools/build_index.py --check   # validate only; fail if stale

The registry is static files: `index.json` plus
`components/<id>/<version>/component.toml` and its `files/` payload.
Component ids may contain `/` (e.g. `architecture/hexagonal`).
Published versions are immutable: never edit a version directory
after release; add a new version instead. This script recomputes the
SHA-256 of every file under every version directory and writes
index.json deterministically (sorted components, versions and file
paths), so re-running it on an unchanged tree is a no-op.

Validation failures exit 1 with every problem listed:
- manifest id/version match the directory path; category is known
- op sources exist inside the payload; dest/source paths are safe
  (relative, no `..`, no absolute paths)
- marker ids are unique per component and prefixed with its id
- copy destinations do not collide across components (one skeleton
  owner per shared file; other components use marker-block,
  toml-key or json-merge ops)
- depends_on targets exist; every `requires` capability is provided
  by at least one component in the registry
- `next_steps`, when present, is a list of strings; generator arg
  `format`, when present, is kebab-case, snake_case or identifier
- placeholders in payload text are known: {{project_name}},
  {{author}}, {{option:<name>}}, {{arg:<name>}} (GitHub Actions
  ${{ ... }} expressions are allowed verbatim)
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
COMPONENTS = ROOT / "components"
INDEX = ROOT / "index.json"

CATEGORIES = {
    "architecture": {"exclusive": True, "required": True},
    "quality": {},
    "http": {},
    "cli": {},
    "database": {},
    "web": {},
}
OP_KINDS = {"copy", "marker-block", "toml-key", "json-merge"}
OWNERSHIP = {"tool-owned", "handed-over", "shared-structured"}
OPTION_TYPES = {"bool", "string", "select"}
ARG_FORMATS = {"kebab-case", "snake_case", "identifier"}
VERSION_RE = re.compile(r"^\d+\.\d+\.\d+$")
PLACEHOLDER_RE = re.compile(r"\{\{([^}]*)\}\}")
GITHUB_EXPR_PREFIXES = ("github.", "runner.", "secrets.", "matrix.", "needs.", "env.", "vars.", "inputs.")


def version_key(version: str) -> tuple[int, ...]:
    return tuple(int(part) for part in version.split("."))


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def safe_path(value: str) -> bool:
    return bool(value) and not value.startswith(("/", "\\")) and ".." not in Path(value).parts


def check_placeholders(path: Path, rel: str, errors: list[str]) -> None:
    try:
        text = path.read_text(encoding="utf-8")
    except UnicodeDecodeError:
        return  # binary payload: copied verbatim, no substitution
    for match in PLACEHOLDER_RE.finditer(text):
        inner = match.group(1).strip()
        if inner in ("project_name", "author"):
            continue
        if inner.startswith(("option:", "arg:")) and len(inner.split(":", 1)[1]) > 0:
            continue
        # GitHub Actions expressions appear as ${{ ... }} in CI payloads.
        if match.start() > 0 and text[match.start() - 1] == "$" and inner.startswith(GITHUB_EXPR_PREFIXES):
            continue
        errors.append(f"{rel}: unknown placeholder {{{{{inner}}}}}")


def validate_ops(manifest: dict, version_dir: Path, label: str,
                 errors: list[str], copy_dests: dict[str, str]) -> None:
    markers: set[str] = set()
    comp_id = manifest.get("id", "")
    all_ops = list(manifest.get("ops", []))
    for generator in manifest.get("generators", []):
        all_ops.extend(generator.get("ops", []))
    for op in all_ops:
        kind = op.get("kind")
        if kind not in OP_KINDS:
            errors.append(f"{label}: unknown op kind {kind!r}")
            continue
        if op.get("ownership") not in OWNERSHIP:
            errors.append(f"{label}: op {kind} has unknown ownership {op.get('ownership')!r}")
        dest = op.get("dest", "")
        # Generator dests contain {{arg:...}} placeholders; check the rest.
        if not safe_path(re.sub(r"\{\{[^}]*\}\}", "x", dest)):
            errors.append(f"{label}: unsafe dest path {dest!r}")
        if kind in ("copy", "marker-block", "json-merge"):
            source = op.get("source", "")
            if not safe_path(source):
                errors.append(f"{label}: unsafe source path {source!r}")
            elif not (version_dir / source).exists():
                errors.append(f"{label}: op source does not exist: {source}")
        if kind == "copy":
            # Collision is per generated file, not per directory: two
            # components may copy disjoint files into one tree (docs/),
            # but no file may have two owners.
            source_path = version_dir / op.get("source", "")
            if source_path.is_dir():
                generated = [f"{dest}/{p.relative_to(source_path).as_posix()}"
                             for p in sorted(source_path.rglob("*")) if p.is_file()]
            else:
                generated = [dest]
            for generated_file in generated:
                owner = copy_dests.get(generated_file)
                if owner is not None and owner != comp_id:
                    errors.append(
                        f"{label}: copy dest {generated_file!r} also copied by "
                        f"{owner!r}; shared files need one skeleton owner "
                        "plus marker/toml ops")
                copy_dests[generated_file] = comp_id
        if kind == "marker-block":
            marker = op.get("marker", "")
            if not marker.startswith(f"{comp_id}:"):
                errors.append(f"{label}: marker {marker!r} must be prefixed with '{comp_id}:'")
            if marker in markers:
                errors.append(f"{label}: duplicate marker {marker!r}")
            markers.add(marker)
            if not op.get("comment"):
                errors.append(f"{label}: marker-block {marker!r} missing comment prefix")
        if kind == "toml-key":
            if op.get("mode") not in ("append-unique", "set"):
                errors.append(f"{label}: toml-key {op.get('key')!r} has unknown mode {op.get('mode')!r}")
            if not op.get("key") or "value" not in op:
                errors.append(f"{label}: toml-key op needs key and value")


def main() -> int:
    check_only = "--check" in sys.argv[1:]
    errors: list[str] = []
    components: dict[str, dict] = {}
    copy_dests: dict[str, str] = {}
    provided: set[str] = set()
    manifests: list[tuple[str, dict]] = []

    manifest_paths = sorted(COMPONENTS.rglob("component.toml")) if COMPONENTS.is_dir() else []
    if not manifest_paths:
        print("build_index: no components found under components/")
        return 1

    for manifest_path in manifest_paths:
        version_dir = manifest_path.parent
        version = version_dir.name
        comp_id = version_dir.parent.relative_to(COMPONENTS).as_posix()
        label = f"{comp_id}@{version}"
        try:
            manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
        except tomllib.TOMLDecodeError as exc:
            errors.append(f"{label}: component.toml does not parse: {exc}")
            continue
        manifests.append((label, manifest))

        if manifest.get("id") != comp_id:
            errors.append(f"{label}: manifest id {manifest.get('id')!r} != path id {comp_id!r}")
        if manifest.get("version") != version:
            errors.append(f"{label}: manifest version {manifest.get('version')!r} != path version {version!r}")
        if not VERSION_RE.match(version):
            errors.append(f"{label}: version is not MAJOR.MINOR.PATCH")
        if manifest.get("category") not in CATEGORIES:
            errors.append(f"{label}: unknown category {manifest.get('category')!r} "
                          f"(known: {sorted(CATEGORIES)})")
        for field in ("description", "engine"):
            if not manifest.get(field):
                errors.append(f"{label}: manifest missing {field!r}")
        for option in manifest.get("options", []):
            if option.get("type") not in OPTION_TYPES:
                errors.append(f"{label}: option {option.get('name')!r} has unknown type "
                              f"{option.get('type')!r}")
            if option.get("type") == "select" and not option.get("choices"):
                errors.append(f"{label}: select option {option.get('name')!r} needs choices")
        next_steps = manifest.get("next_steps")
        if next_steps is not None and not (
                isinstance(next_steps, list)
                and all(isinstance(step, str) for step in next_steps)):
            errors.append(f"{label}: next_steps must be a list of strings")
        for generator in manifest.get("generators", []):
            for arg in generator.get("args", []):
                if "format" in arg and arg["format"] not in ARG_FORMATS:
                    errors.append(f"{label}: generator {generator.get('name')!r} "
                                  f"arg {arg.get('name')!r} has unknown format "
                                  f"{arg['format']!r} (known: {sorted(ARG_FORMATS)})")

        validate_ops(manifest, version_dir, label, errors, copy_dests)
        provided.update(manifest.get("provides", []))

        files = {}
        for path in sorted(p for p in version_dir.rglob("*") if p.is_file()):
            rel = path.relative_to(version_dir).as_posix()
            files[rel] = sha256(path)
            check_placeholders(path, f"{label}/{rel}", errors)

        entry = components.setdefault(comp_id, {
            "id": comp_id,
            "category": manifest.get("category"),
            "description": manifest.get("description"),
            "versions": [],
        })
        if entry["category"] != manifest.get("category"):
            errors.append(f"{label}: category differs from other versions of {comp_id}")
        entry["versions"].append({
            "version": version,
            "path": version_dir.relative_to(ROOT).as_posix(),
            "files": files,
        })

    known_ids = set(components)
    for label, manifest in manifests:
        for dep in manifest.get("depends_on", []):
            if dep.get("id") not in known_ids:
                errors.append(f"{label}: depends_on unknown component {dep.get('id')!r}")
        for capability in manifest.get("requires", []):
            if capability not in provided:
                errors.append(f"{label}: requires capability {capability!r} "
                              "that no component provides")

    if errors:
        print(f"build_index: {len(errors)} problem(s)")
        for error in errors:
            print(f"  - {error}")
        return 1

    for entry in components.values():
        entry["versions"].sort(key=lambda v: version_key(v["version"]))
        # Description of the newest version wins in the index.
        newest = entry["versions"][-1]["version"]
        for label, manifest in manifests:
            if label == f"{entry['id']}@{newest}":
                entry["description"] = manifest.get("description")

    index = {
        "schema": 1,
        "name": "soratemp-registry",
        "categories": CATEGORIES,
        "blocklist": [],
        "components": [components[key] for key in sorted(components)],
    }
    rendered = json.dumps(index, indent=2, ensure_ascii=False) + "\n"
    if check_only:
        if not INDEX.exists() or INDEX.read_text(encoding="utf-8") != rendered:
            print("build_index: index.json is stale; run python3 tools/build_index.py")
            return 1
        print("build_index: ok (index.json current)")
        return 0
    INDEX.write_text(rendered, encoding="utf-8")
    total_files = sum(len(v["files"]) for c in components.values() for v in c["versions"])
    print(f"build_index: ok ({len(components)} components, "
          f"{sum(len(c['versions']) for c in components.values())} versions, "
          f"{total_files} files checksummed)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
