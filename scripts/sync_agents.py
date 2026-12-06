#!/usr/bin/env python3
"""Install wa-skills guidance and tools for each agent harness on this machine.

1. Write AGENTS.md plus every tools/<name>/AGENTS.md between the wa-skills
   markers in each harness's global instruction file. Text outside the
   markers, such as the block that `sq agents` manages, stays as it is.
2. Run scripts/install_rust.sh and every tools/<name>/install.sh. Each one
   installs a third-party dependency only when it is missing.
3. Build the Rust workspace and link each tools/<name> binary into ~/.local/bin.
4. Link each skill folder (skills/<name> or tools/<name>, with a SKILL.md) into
   ~/.agents/skills.

Usage: python3 scripts/sync_agents.py
"""
from pathlib import Path
import shutil
import subprocess
import sys

REPO = Path(__file__).resolve().parent.parent
SOURCE = REPO / "AGENTS.md"
TOOLS = REPO / "tools"
SKILLS = REPO / "skills"
BIN_DIR = Path.home() / ".local/bin"
SKILLS_DIR = Path.home() / ".agents/skills"
TARGETS = [
    Path.home() / ".config/goose/AGENTS.md",
    Path.home() / ".claude/CLAUDE.md",
    Path.home() / ".codex/AGENTS.md",
    Path.home() / ".gemini/GEMINI.md",
]
BEGIN = b"<!-- BEGIN wa-skills managed block (edit wa-skills/AGENTS.md, then run scripts/sync_agents.py) -->"
END = b"<!-- END wa-skills managed block -->"


def with_managed_block(existing_text, managed_block):
    """Return existing_text with its managed block replaced, or added at the end."""
    begin_count = existing_text.count(BEGIN)
    end_count = existing_text.count(END)

    if begin_count == 0 and end_count == 0:
        separator = b""
        if existing_text:
            separator = b"\n" if existing_text.endswith(b"\n") else b"\n\n"
        return existing_text + separator + managed_block + b"\n"

    if begin_count != 1 or end_count != 1:
        raise ValueError("expected one BEGIN marker and one END marker")

    text_before_block, _, remainder = existing_text.partition(BEGIN)
    _, closing_marker, text_after_block = remainder.partition(END)
    if not closing_marker:
        raise ValueError("END marker precedes BEGIN marker")
    return text_before_block + managed_block + text_after_block


def guidance():
    """Core AGENTS.md followed by each tool's AGENTS.md, in name order."""
    parts = [SOURCE.read_bytes().rstrip()]
    for snippet in sorted(TOOLS.glob("*/AGENTS.md")):
        parts.append(snippet.read_bytes().rstrip())
    return b"\n\n".join(parts) + b"\n"


def install_dependencies():
    """Run each install script; a failure is reported and the sync goes on."""
    scripts = [REPO / "scripts/install_rust.sh"] + sorted(TOOLS.glob("*/install.sh"))
    for script in scripts:
        if subprocess.run([str(script)]).returncode != 0:
            print(f"failed     {script.relative_to(REPO)}")


def tool_links():
    """(link path, target) for every tool command and every skill."""
    binaries = [manifest.parent.name for manifest in sorted(TOOLS.glob("*/Cargo.toml"))]
    links = [(BIN_DIR / name, REPO / "target/release" / name) for name in binaries]
    skills = sorted(SKILLS.glob("*/SKILL.md")) + sorted(TOOLS.glob("*/SKILL.md"))
    links += [(SKILLS_DIR / skill.parent.name, skill.parent) for skill in skills]
    return links


def sync_link(link, target):
    """Point link at target. Replace an old symlink; never replace a real file or folder."""
    if link.is_symlink() and link.resolve() == target:
        print(f"unchanged  {link}")
        return
    if link.exists() and not link.is_symlink():
        print(f"skipped    {link} (a real file or folder is there; remove it to link {target})")
        return
    link.parent.mkdir(parents=True, exist_ok=True)
    link.unlink(missing_ok=True)
    link.symlink_to(target)
    print(f"linked     {link} -> {target}")


def main():
    source = guidance()
    if BEGIN in source or END in source:
        sys.exit(f"{SOURCE}: contains a reserved sync marker")
    managed_block = BEGIN + b"\n" + source + END

    updates = {}
    for target in TARGETS:
        if target.resolve() == SOURCE:
            print(f"unchanged  {target} (shared source)")
            continue
        existing_text = target.read_bytes() if target.exists() else b""
        try:
            updated_text = with_managed_block(existing_text, managed_block)
        except ValueError as error:
            sys.exit(f"{target}: {error}")

        if updated_text == existing_text:
            print(f"unchanged  {target}")
            continue

        updates[target] = updated_text

    for target, updated_text in updates.items():
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(updated_text)
        print(f"updated    {target}")

    install_dependencies()
    # rustup installs into ~/.cargo/bin, which may not be on PATH in this shell yet.
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
    try:
        build = subprocess.run([cargo, "build", "--release", "--quiet"], cwd=REPO)
    except FileNotFoundError:
        sys.exit("cargo not found; tool links were not updated")
    if build.returncode != 0:
        sys.exit("cargo build failed; tool links were not updated")
    for link, target in tool_links():
        sync_link(link, target)


if __name__ == "__main__":
    main()
