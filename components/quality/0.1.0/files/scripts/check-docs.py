#!/usr/bin/env python3
"""Documentation checks: frontmatter, links, line budgets.

Stdlib only. Run from anywhere; paths resolve from the repository root
(the parent of this script's directory). Exit 1 with every violation
listed, exit 0 when clean.

Deliberately narrower than a full docs standard: components add docs
(ADRs, nested AGENTS.md) independently, so index completeness is a
human protocol (see AGENTS.md), not a gate. What is gated: every doc
carries valid frontmatter, every relative link resolves, and the
always-read files stay within their line budgets.
"""

from __future__ import annotations

import re
import sys
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOCS = ROOT / "docs"

REQUIRED_FIELDS = ("title", "kind", "status", "created", "updated")
KINDS = {
    "adr", "spec", "plan", "tasks", "guide", "reference",
    "runbook", "research", "state",
}
STATUSES = {
    "draft", "proposed", "accepted", "implemented", "current",
    "deprecated", "superseded", "rejected",
}
FRONTMATTER_EXEMPT = {"docs/README.md"}
LINK_EXEMPT_PREFIXES = ("docs/templates/",)
LINE_BUDGETS = {
    "AGENTS.md": 180,
    "crates/AGENTS.md": 80,
    "web/AGENTS.md": 80,
    "docs/state/current.md": 100,
}
LINK_RE = re.compile(r"\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
FENCE_RE = re.compile(r"^```.*?^```", re.MULTILINE | re.DOTALL)


def rel(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def parse_frontmatter(text: str) -> dict[str, str] | None:
    if not text.startswith("---\n"):
        return None
    end = text.find("\n---", 4)
    if end == -1:
        return None
    fields: dict[str, str] = {}
    for line in text[4:end].splitlines():
        if ":" in line and not line.startswith((" ", "\t", "-")):
            key, _, value = line.partition(":")
            fields[key.strip()] = value.strip().strip("\"'")
    return fields


def check_frontmatter(path: Path, text: str, errors: list[str]) -> None:
    name = rel(path)
    if name in FRONTMATTER_EXEMPT or name.startswith("docs/templates/"):
        return
    fields = parse_frontmatter(text)
    if fields is None:
        errors.append(f"{name}: missing frontmatter block")
        return
    for field in REQUIRED_FIELDS:
        if not fields.get(field):
            errors.append(f"{name}: frontmatter missing '{field}'")
    if fields.get("kind") and fields["kind"] not in KINDS:
        errors.append(f"{name}: unknown kind '{fields['kind']}' (allowed: {sorted(KINDS)})")
    if fields.get("status") and fields["status"] not in STATUSES:
        errors.append(f"{name}: unknown status '{fields['status']}' (allowed: {sorted(STATUSES)})")
    for field in ("created", "updated"):
        value = fields.get(field, "")
        if value:
            try:
                date.fromisoformat(value)
            except ValueError:
                errors.append(f"{name}: frontmatter '{field}' is not YYYY-MM-DD: {value!r}")


def check_links(path: Path, text: str, errors: list[str]) -> None:
    name = rel(path)
    if name.startswith(LINK_EXEMPT_PREFIXES):
        return
    body = FENCE_RE.sub("", text)
    for target in LINK_RE.findall(body):
        if target.startswith(("http://", "https://", "mailto:", "#")):
            continue
        target_path = target.split("#", 1)[0]
        if not target_path:
            continue
        if not (path.parent / target_path).resolve().exists():
            errors.append(f"{name}: broken link -> {target}")


def main() -> int:
    errors: list[str] = []
    if not DOCS.is_dir():
        print("check-docs: docs/ directory missing")
        return 1
    doc_files = sorted(DOCS.rglob("*.md"))
    for path in doc_files:
        text = path.read_text(encoding="utf-8")
        check_frontmatter(path, text, errors)
        check_links(path, text, errors)
    for extra in ("AGENTS.md", "crates/AGENTS.md", "web/AGENTS.md"):
        path = ROOT / extra
        if path.exists():
            check_links(path, path.read_text(encoding="utf-8"), errors)
    for name, budget in LINE_BUDGETS.items():
        path = ROOT / name
        if path.exists() and len(path.read_text(encoding="utf-8").splitlines()) > budget:
            errors.append(f"{name}: exceeds line budget of {budget}")
    if errors:
        print(f"check-docs: {len(errors)} violation(s)")
        for error in errors:
            print(f"  - {error}")
        return 1
    print(f"check-docs: ok ({len(doc_files)} docs, frontmatter and links clean)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
