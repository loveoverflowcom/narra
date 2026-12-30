#!/usr/bin/env python3
"""Check relative links in Markdown files and the front matter of agent skills."""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MAX_DESCRIPTION = 500  # Codex truncates or rejects longer ones.


def slug(heading: str) -> str:
    """The anchor GitHub gives a heading."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def without_code(text: str) -> str:
    return re.sub(r"^ *```.*?^ *```", "", text, flags=re.DOTALL | re.MULTILINE)


def check_links(path: Path) -> list[str]:
    errors = []
    for target in re.findall(r"\]\(([^)\s]+)\)", without_code(path.read_text("utf-8"))):
        if re.match(r"[a-z]+:", target):
            continue
        name, _, anchor = target.partition("#")
        file = (path.parent / name).resolve() if name else path
        if not file.exists():
            errors.append(f"broken link: {target}")
        elif anchor:
            headings = re.findall(r"^#+ (.+)$", without_code(file.read_text("utf-8")), re.MULTILINE)
            if anchor not in map(slug, headings):
                errors.append(f"broken anchor: {target}")
    return errors


def check_skill(path: Path) -> list[str]:
    match = re.match(r"---\nname: (.+)\ndescription: (.+)\n---\n", path.read_text("utf-8"))
    if not match:
        return ["front matter must be exactly `name` and `description`, one line each"]
    name, description = match.groups()
    errors = []
    if name != path.parent.name:
        errors.append(f"name {name!r} differs from the directory")
    if len(description) > MAX_DESCRIPTION:
        errors.append(f"description has {len(description)} characters, over {MAX_DESCRIPTION}")
    if ": " in description:
        errors.append("description contains ': ', which YAML reads as a mapping")
    if f"`{name}`" not in (ROOT / "AGENTS.md").read_text("utf-8"):
        errors.append("not listed in AGENTS.md")
    return errors


def main() -> int:
    command = ["git", "ls-files", "--cached", "--others", "--exclude-standard", "*.md"]
    listed = subprocess.run(command, cwd=ROOT, check=True, capture_output=True, text=True)
    files = [ROOT / line for line in listed.stdout.splitlines()]
    failed = False
    for path in filter(Path.exists, files):
        errors = check_links(path)
        if path.name == "SKILL.md":
            errors += check_skill(path)
        for error in errors:
            print(f"{path.relative_to(ROOT)}: {error}")
            failed = True
    print(f"checked {len(files)} Markdown files")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
