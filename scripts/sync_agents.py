#!/usr/bin/env python3
"""Copy wa-skills/AGENTS.md into each agent harness's global instruction file.

The copy goes between the wa-skills markers in each target file. Text outside
the markers, such as the block that `sq agents` manages, stays as it is.

Usage: python3 scripts/sync_agents.py
"""
from pathlib import Path
import sys

SOURCE = Path(__file__).resolve().parent.parent / "AGENTS.md"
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


def main():
    source = SOURCE.read_bytes()
    if BEGIN in source or END in source:
        sys.exit(f"{SOURCE}: contains a reserved sync marker")
    if not source.endswith(b"\n"):
        source += b"\n"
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


if __name__ == "__main__":
    main()
