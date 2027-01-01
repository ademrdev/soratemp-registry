#!/usr/bin/env python3
"""Architecture checks: dependency allowlist + banned-pattern greps.

Stdlib only. The dependency rules come from `cargo metadata --no-deps`
(normal/build dependencies are allowlisted per layer; dev-dependencies
are checked for direction and the async-trait ban, since test tooling
legitimately varies). Source greps cover what Cargo cannot see: env,
clock and ID generation in the core, serde in domain, async-trait
anywhere, and panicking calls in production code.

Exit 1 with every violation listed, exit 0 when clean. Rules and
rationale: AGENTS.md, docs/reference/architecture.md, ADRs 0001/0010-0013.
"""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# External (non-workspace) normal dependencies allowed per layer.
# Adapters are deliberately denylist-based: a new adapter legitimately
# brings a new driver crate (lettre, aws-sdk-s3, tonic, ...), and the
# architecture rule is about direction, not about which driver.
EXTERNAL_ALLOW = {
    "domain": {"thiserror"},
    "application": {"thiserror"},
    "config": {"dotenvy", "thiserror"},
    "conformance": {"thiserror", "tokio", "uuid", "jiff"},
    "bin": {"anyhow", "tokio", "tracing", "tracing-subscriber"},
}
EXTERNAL_DENY = {
    "incoming": {"relora", "dotenvy", "async-trait"},
    "outgoing": {"axum", "clap", "dotenvy", "async-trait", "tower", "tower-http"},
}
# Workspace dependencies allowed per layer. "incoming"/"outgoing" in a
# bin's set match any adapter package by layer.
WORKSPACE_ALLOW = {
    "domain": set(),
    "application": {"domain"},
    "config": set(),
    "conformance": {"domain", "application"},
    "incoming": {"domain", "application"},
    "outgoing": {"domain", "application"},
    # Bins may name domain port traits: the composition root wires
    # concrete adapters into use cases generic over those traits.
    "bin": {"domain", "application", "config", "incoming", "outgoing"},
}
# Dev-dependencies: direction still holds, plus the conformance suite
# is available to outgoing adapters. Bins may dev-depend on anything
# except async-trait (integration tests wire real adapters).
WORKSPACE_DEV_ALLOW = {
    "domain": set(),
    "application": {"domain"},
    "config": set(),
    "conformance": {"domain", "application"},
    "incoming": {"domain", "application", "conformance"},
    "outgoing": {"domain", "application", "conformance"},
    "bin": None,  # unrestricted
}
BANNED_EVERYWHERE = {"async-trait"}


def layer_of(package: dict) -> str | None:
    manifest = Path(package["manifest_path"])
    try:
        rel = manifest.parent.relative_to(ROOT).as_posix()
    except ValueError:
        return None
    name = package["name"]
    if rel == "crates/domain":
        return "domain"
    if rel == "crates/application":
        return "application"
    if rel == "crates/config":
        return "config"
    if "conformance" in name or "conformance" in rel:
        return "conformance"
    if rel.startswith("crates/infrastructure/incoming/") or name.startswith("incoming-"):
        return "incoming"
    if rel.startswith("crates/infrastructure/outgoing/") or name.startswith("outgoing-"):
        return "outgoing"
    if rel.startswith("bins/"):
        return "bin"
    return None


def check_dependencies(errors: list[str]) -> None:
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")
    if not Path(cargo).exists():
        errors.append("cargo not found on PATH or in ~/.cargo/bin; dependency check skipped")
        return
    try:
        out = subprocess.run(
            [cargo, "metadata", "--no-deps", "--format-version", "1"],
            cwd=ROOT, capture_output=True, text=True, timeout=120,
        )
    except (FileNotFoundError, subprocess.TimeoutExpired) as exc:
        errors.append(f"cargo metadata could not run ({exc}); dependency check skipped")
        return
    if out.returncode != 0:
        errors.append(f"cargo metadata failed: {out.stderr.strip()[:500]}")
        return
    metadata = json.loads(out.stdout)
    packages = metadata["packages"]
    workspace_names = {p["name"] for p in packages}
    layers = {p["name"]: layer_of(p) for p in packages}

    for package in packages:
        name = package["name"]
        layer = layers[name]
        if layer is None:
            errors.append(
                f"{name}: workspace package outside the known layers "
                "(domain/application/config/conformance/incoming/outgoing/bins); "
                "classify it in scripts/check-architecture.py and ADR it"
            )
            continue
        for dep in package["dependencies"]:
            dep_name = dep["name"]
            kind = dep.get("kind") or "normal"  # None means normal
            if dep_name in BANNED_EVERYWHERE:
                errors.append(f"{name}: depends on banned crate '{dep_name}' (use BoxFuture ports, ADR 0010)")
                continue
            if dep_name in workspace_names:
                dep_layer = layers.get(dep_name)
                if kind == "dev":
                    allowed = WORKSPACE_DEV_ALLOW[layer]
                    if allowed is None:
                        continue
                    ok = dep_name in allowed or dep_layer in allowed
                else:
                    allowed = WORKSPACE_ALLOW[layer]
                    ok = dep_name in allowed or dep_layer in allowed
                if not ok:
                    errors.append(
                        f"{name} ({layer}) -> {dep_name} ({dep_layer})"
                        f"{' [dev]' if kind == 'dev' else ''}: dependency direction violation"
                    )
            elif kind != "dev":
                if layer in EXTERNAL_ALLOW and dep_name not in EXTERNAL_ALLOW[layer]:
                    errors.append(
                        f"{name} ({layer}) -> {dep_name}: not in the {layer} "
                        f"external allowlist {sorted(EXTERNAL_ALLOW[layer])}"
                    )
                if layer in EXTERNAL_DENY and dep_name in EXTERNAL_DENY[layer]:
                    errors.append(f"{name} ({layer}) -> {dep_name}: banned for {layer} adapters")


# --- source greps -----------------------------------------------------------

# (pattern, description, scope) where scope selects source trees.
CORE = ("crates/domain/src", "crates/application/src")
INNER = ("crates/domain/src", "crates/application/src",
         "crates/infrastructure/incoming", "crates/infrastructure/outgoing",
         "crates/infrastructure/outgoing/conformance/src")
ALL_SRC = ("crates", "bins")

GREPS = [
    (r"\basync_trait\b", "async-trait is banned; ports return BoxFuture (ADR 0010)", ALL_SRC),
    (r"\bstd::env\b|\benv::var", "environment access outside config/bins", INNER),
    (r"\bdotenvy\b", "dotenvy outside config", INNER),
    (r"\bSystemTime::now\b|\bInstant::now\b|\bUtc::now\b|\bLocal::now\b"
     r"|\bOffsetDateTime::now\b|\bTimestamp::now\b|\bZoned::now\b",
     "wall-clock access in domain/application; pass time in or use a port", CORE),
    (r"\bUuid::new\b|\bnew_v4\b|\brand::",
     "ID/RNG generation in domain/application; pass values in or use a port", CORE),
    (r"\bserde\b|\bSerialize\b|\bDeserialize\b",
     "serialisation in domain; boundary DTOs/records live in adapters",
     ("crates/domain/src",)),
    (r"\.unwrap\(\)|\.unwrap_err\(\)|\.expect\(|\.expect_err\(|\bpanic!|\btodo!|\bunimplemented!",
     "panicking call in production code (rule 7; tests are exempt)", ALL_SRC),
]

PANIC_PATTERN = GREPS[-1][0]


def production_lines(text: str):
    """Yield (lineno, line) outside #[cfg(test)] modules.

    Tracks brace depth from a `#[cfg(test)]` attribute followed by a
    `mod ... {`. Lines that are pure comments are skipped by callers
    for the panic grep only via the allowlist below.
    """
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if "#[cfg(test)]" in line:
            # Look ahead for the module opening brace.
            j = i + 1
            while j < len(lines) and "{" not in lines[j] and ";" not in lines[j]:
                j += 1
            if j < len(lines) and "{" in lines[j] and "mod " in " ".join(lines[i:j + 1]):
                depth = 0
                k = j
                while k < len(lines):
                    depth += lines[k].count("{") - lines[k].count("}")
                    if k > j and depth <= 0:
                        break
                    k += 1
                i = k + 1
                continue
        yield i + 1, line
        i += 1


def is_test_file(path: Path) -> bool:
    parts = path.parts
    return "tests" in parts or path.name in ("tests.rs",) or path.name.endswith("_tests.rs")


def check_sources(errors: list[str]) -> None:
    compiled = [(re.compile(p), desc, scope) for p, desc, scope in GREPS]
    for pattern, desc, scope in compiled:
        for tree in scope:
            base = ROOT / tree
            if not base.exists():
                continue
            for path in sorted(base.rglob("*.rs")):
                if is_test_file(path):
                    continue
                # The conformance suite is test-support code (dev-only):
                # assert/unwrap are its job, rule 7 does not apply.
                if desc.startswith("panicking") and "conformance" in path.parts:
                    continue
                # Only src/ trees count for crate-wide scopes.
                if tree in ("crates", "bins") and "src" not in path.parts:
                    continue
                text = path.read_text(encoding="utf-8", errors="replace")
                for lineno, line in production_lines(text):
                    stripped = line.strip()
                    if stripped.startswith("//"):
                        continue
                    if "clippy::unwrap_used" in line or "clippy::expect_used" in line \
                            or "clippy::panic" in line:
                        continue
                    if pattern.search(line):
                        rel = path.relative_to(ROOT).as_posix()
                        errors.append(f"{rel}:{lineno}: {desc}: {stripped[:100]}")
    # async-trait in any Cargo.toml (including the workspace table).
    for path in sorted(ROOT.rglob("Cargo.toml")):
        if "target" in path.parts or "web" in path.parts:
            continue
        if "async-trait" in path.read_text(encoding="utf-8", errors="replace"):
            rel = path.relative_to(ROOT).as_posix()
            errors.append(f"{rel}: declares banned crate 'async-trait' (ADR 0010)")


def main() -> int:
    errors: list[str] = []
    check_dependencies(errors)
    check_sources(errors)
    # De-duplicate while keeping order (overlapping scopes).
    seen: set[str] = set()
    unique = [e for e in errors if not (e in seen or seen.add(e))]
    if unique:
        print(f"check-architecture: {len(unique)} violation(s)")
        for error in unique:
            print(f"  - {error}")
        return 1
    print("check-architecture: ok (dependency allowlist + banned patterns)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
