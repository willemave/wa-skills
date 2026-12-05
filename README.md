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

## Agent guidance and CLI tools

`AGENTS.md` holds the core guidance. Each folder under `tools/` adds one CLI:

| Tool | What agents use it for | Install |
|---|---|---|
| `tools/exa-search` | Public web search through Exa | `./tools/exa-search/install.sh` builds the patched `websearch` crate |
| `tools/researchbuddy` | Long, source-backed research runs | `brew tap willemave/researchbuddy && brew install researchbuddy` |
| `tools/juice` | Designed HTML pages from a brief (Juice API) | none; needs `JUICE_AI` in `~/.env` |
| `tools/surf` | The user's logged-in Chrome | `./tools/surf/install.sh`, then load the extension it prints |
| `tools/cua-driver` | Native desktop apps | Cua Driver app |

A tool folder can hold:

- `AGENTS.md`: short guidance that goes into every agent's global instructions.
- `bin/<command>`: a script we maintain here, linked into `~/.local/bin`.
- `SKILL.md`: detailed instructions loaded on demand; the folder is linked into `~/.agents/skills`.
- `install.sh`: setup for a tool that lives outside this repo.

After you change any of these, run this from the main checkout (`~/Development/wa-skills`). The links point at the checkout you run it from, so a worktree's links break when the worktree is removed.

```sh
python3 scripts/sync_agents.py
```

It writes the core `AGENTS.md` and every tool `AGENTS.md` into a managed block in Codex's `~/.codex/AGENTS.md`, Claude Code's `~/.claude/CLAUDE.md`, Gemini CLI's `~/.gemini/GEMINI.md`, and Goose's `~/.config/goose/AGENTS.md`, then links the tool commands and skills. It never replaces a real file or folder with a link; it prints `skipped` instead.

The `exa-search` launcher uses `EXA_API_KEY` from the environment or reads it from the local Newsly `.env`. The installer builds crates.io `websearch` 0.1.1 with a patch for the Exa API response and result limit.

The old exa-search installer copied the launcher into `~/.local/bin`. On a machine set up that way, delete `~/.local/bin/exa-search` once so the sync can link it.
