#!/usr/bin/env python3
"""Install wa-skills guidance and tools for each agent harness on this machine.

1. Write AGENTS.md plus every tools/<name>/AGENTS.md between the wa-skills
   markers in each harness's global instruction file. Text outside the
   markers, such as the block that `sq agents` manages, stays as it is.
   The `pi` command reads its file itself; Buzz's Pi agents get it from the
   package in pi/, which this links and lists in Pi's settings.
2. Run scripts/install_rust.sh and every tools/<name>/install.sh. Each one
   installs a third-party dependency when it is missing or too old.
3. Build the Rust workspace and link each tools/<name> binary into ~/.local/bin.
4. Link each skill folder (skills/<name> or tools/<name>, with a SKILL.md) into
   ~/.agents/skills.

Usage: python3 scripts/sync_agents.py [--exclude TOOL ...]
"""
import argparse
import json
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
PI_DIR = Path.home() / ".pi/agent"
PI_PACKAGE_LINK = PI_DIR / "local-packages/wa-guidance"
TARGETS = [
    Path.home() / ".config/goose/AGENTS.md",
    Path.home() / ".claude/CLAUDE.md",
    Path.home() / ".codex/AGENTS.md",
    Path.home() / ".gemini/GEMINI.md",
    PI_DIR / "AGENTS.md",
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


def guidance(excluded):
    """Core AGENTS.md followed by each tool's AGENTS.md, in name order."""
    parts = [SOURCE.read_bytes().rstrip()]
    for snippet in sorted(TOOLS.glob("*/AGENTS.md")):
        if snippet.parent.name in excluded:
            continue
        parts.append(snippet.read_bytes().rstrip())
    return b"\n\n".join(parts) + b"\n"


def install_dependencies(excluded):
    """Run each install script; a failure is reported and the sync goes on."""
    scripts = [REPO / "scripts/install_rust.sh"] + [
        s for s in sorted(TOOLS.glob("*/install.sh")) if s.parent.name not in excluded
    ]
    for script in scripts:
        if subprocess.run([str(script)]).returncode != 0:
            print(f"failed     {script.relative_to(REPO)}")


def rust_binaries(excluded):
    """Names of non-excluded Rust tool crates under tools/."""
    return [
        manifest.parent.name
        for manifest in sorted(TOOLS.glob("*/Cargo.toml"))
        if manifest.parent.name not in excluded
    ]


def tool_links(excluded):
    """(link path, target) for every non-excluded tool command and every skill."""
    binaries = rust_binaries(excluded)
    links = [(BIN_DIR / name, REPO / "target/release" / name) for name in binaries]
    skills = sorted(SKILLS.glob("*/SKILL.md")) + [
        s for s in sorted(TOOLS.glob("*/SKILL.md")) if s.parent.name not in excluded
    ]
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


def register_pi_package():
    """List the linked pi/ package in Pi's settings, where Buzz looks for Pi packages."""
    settings_path = PI_DIR / "settings.json"
    settings = json.loads(settings_path.read_text()) if settings_path.exists() else {}
    packages = settings.setdefault("packages", [])
    if str(PI_PACKAGE_LINK) in packages:
        print(f"unchanged  {settings_path}")
        return
    packages.append(str(PI_PACKAGE_LINK))
    settings_path.write_text(json.dumps(settings, indent=2, ensure_ascii=False) + "\n")
    print(f"updated    {settings_path} (restart Buzz to load the package)")


def main():
    parser = argparse.ArgumentParser(description="Sync wa-skills guidance, tools, and skills.")
    parser.add_argument(
        "--exclude",
        nargs="*",
        default=[],
        help="Tool folder names under tools/ to skip (e.g. x-cli reddit-cli juice).",
    )
    profiles = parser.add_mutually_exclusive_group()
    for name in ("work", "home"):
        profiles.add_argument("--" + name, dest="profile", action="store_const", const=name)
    parser.add_argument("--guidance-only", action="store_true", help="Skip tool and skill installation")
    args = parser.parse_args()
    config = Path.home() / ".config/wa-skills"
    saved = config / "profile"
    profile = args.profile or (saved.read_text().strip() if saved.exists() else "home")
    if profile not in ("work", "home"):
        parser.error("Invalid saved profile. Select --home or --work.")
    excluded = set(args.exclude)

    source = guidance(excluded)
    if profile == "work":
        extra = config / "work.md"
        if not extra.is_file():
            parser.error(f"Create {extra} before selecting --work")
        source += b"\n" + extra.read_bytes().rstrip() + b"\n"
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

    if args.profile:
        config.mkdir(parents=True, exist_ok=True)
        saved.write_text(profile + "\n")
    if args.guidance_only:
        return

    sync_link(PI_PACKAGE_LINK, REPO / "pi")
    register_pi_package()

    install_dependencies(excluded)
    # rustup installs into ~/.cargo/bin, which may not be on PATH in this shell yet.
    cargo = shutil.which("cargo") or str(Path.home() / ".cargo/bin/cargo")
    binaries = rust_binaries(excluded)
    if binaries:
        cmd = [cargo, "build", "--release", "--quiet"]
        if excluded:
            for name in binaries:
                cmd += ["-p", name]
        try:
            build = subprocess.run(cmd, cwd=REPO)
        except FileNotFoundError:
            sys.exit("cargo not found; tool links were not updated")
        if build.returncode != 0:
            sys.exit("cargo build failed; tool links were not updated")
    for link, target in tool_links(excluded):
        sync_link(link, target)


if __name__ == "__main__":
    main()
