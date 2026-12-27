#!/usr/bin/env python3
"""Prints the section of a version in CHANGELOG.md, for the release on GitHub: `release_notes.py v0.3.0`.

Each paragraph and list item becomes one line, because GitHub shows the line breaks in the text of a release. Fails if the tag
isn't the version in Cargo.toml, or if the changelog has no section for it.
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def section(changelog, version):
    """The lines between the title of a version, such as `## v0.3.0 - 2026-12-27`, and the next one."""
    found = re.search(rf"^## v{re.escape(version)}(?: [^\n]*)?\n(.*?)(?=^## |\Z)", changelog, re.MULTILINE | re.DOTALL)
    return found and found[1].strip().splitlines()


def unwrapped(lines):
    result = []
    code = False  # Inside of a code block
    joinable = False  # The next line can belong to the same paragraph or list item
    for line in lines:
        fence = line.lstrip().startswith("```")
        starts_new = re.match(r"\s*([*+-]|\d+\.)\s|\s*[#>|]", line)
        if joinable and line.strip() and not fence and not starts_new:
            result[-1] += " " + line.strip()
            continue
        result.append(line)
        code ^= fence
        joinable = bool(line.strip()) and not code and not fence and not line.lstrip().startswith(("#", "|"))
    return result


def main():
    if len(sys.argv) != 2:
        sys.exit(f"Usage: {sys.argv[0]} <tag>")
    version = sys.argv[1].removeprefix("v")

    crate_version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    if version != crate_version:
        sys.exit(f"The tag is for version {version}, but Cargo.toml has {crate_version}")
    lines = section((ROOT / "CHANGELOG.md").read_text(), version)
    if not lines:
        sys.exit(f"CHANGELOG.md has no section for v{version}")
    print("\n".join(unwrapped(lines)))


if __name__ == "__main__":
    main()
