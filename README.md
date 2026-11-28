# Wave Skills

This directory contains a curated set of Willem's custom Codex skills, copied
from local machine skill roots so they can be checked in and shared.

Copied sources:

- `/Users/willem/.agents/skills`
- `/Users/willem/Development/news_app/.agents/skills`

Excluded sources:

- `/Users/willem/.agents/skills/.system`
- bundled/plugin cache skills under `/Users/willem/.codex/plugins/cache`

The folders here are intended to remain installable as ordinary Codex skill
directories, with each skill rooted at `<skill-name>/SKILL.md`.

Included skills:

- `brainstorming`
- `cleanup`
- `code-review`
- `fix-ci`
- `fix-merge-conflicts`
- `grill-me`
- `hand-compute`
- `verify-this`
- `workflow-from-chats`
- `writing-assistant`

## Exa web search

Install the CLI and sync the shared agent guidance from this checkout.

```sh
./scripts/install_exa_search.sh
python3 scripts/sync_agents.py
exa-search "Rust Cargo documentation" --max-results 1 --format json
```

The installer builds crates.io `websearch` 0.1.1 with a patch for the Exa API response and result limit. The `exa-search` launcher uses `EXA_API_KEY` from the environment or reads it from the local Newsly `.env` at invocation.

The sync script copies `AGENTS.md` into a managed block in Codex's `~/.codex/AGENTS.md`, Claude Code's `~/.claude/CLAUDE.md`, Gemini CLI's `~/.gemini/GEMINI.md`, and Goose's `~/.config/goose/AGENTS.md`.
