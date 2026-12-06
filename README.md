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
- `design-taste`: taste, inspiration, Juice directions and critique for visual work

## Agent guidance and CLI tools

`AGENTS.md` holds the core guidance. Each folder under `tools/` adds one CLI:

| Tool | What agents use it for | Built from |
|---|---|---|
| `tools/exa-search` | Public web search through Exa | Rust, this repo |
| `tools/x-cli` | Read X: search, posts, threads, users, timelines | Rust, this repo |
| `tools/reddit-cli` | Search and read Reddit | Rust, this repo |
| `tools/juice` | Designed HTML pages from a brief (Juice API) | Rust, this repo |
| `tools/codex-image` | Raster images on the ChatGPT subscription (runs `codex exec`) | Rust, this repo; needs `codex login` with ChatGPT |
| `tools/researchbuddy` | Long, source-backed research runs | Homebrew tap `willemave/researchbuddy` |
| `tools/surf` | The user's logged-in Chrome | npm `surf-cli`; load the Chrome extension it prints |
| `tools/cua-driver` | Native desktop apps | Cua Driver installer; grant its macOS permissions |

A tool folder can hold:

- `AGENTS.md`: short guidance that goes into every agent's global instructions.
- `Cargo.toml` and `src/`: a Rust CLI in this repo's workspace. Its binary has the folder's name.
- `SKILL.md`: detailed instructions loaded on demand; the folder is linked into `~/.agents/skills`.
- `install.sh`: installs a third-party dependency when its command is missing. The sync runs every one.

The Rust tools share `crates/wa-tool`: credential lookup, one HTTP agent, API error messages, and small output helpers. Each tool looks for its keys in the environment, then `~/.env`, then `~/Development/news_app/.env`:

| Tool | Keys |
|---|---|
| exa-search | `EXA_API_KEY` |
| x-cli | `X_BEARER_TOKEN` or `X_APP_BEARER_TOKEN` (app-only, read-only) |
| reddit-cli | `REDDIT_CLIENT_ID`, `REDDIT_CLIENT_SECRET`, `REDDIT_USER_AGENT` (app-only token, cached in `~/.cache/wa-tools`) |
| juice | `JUICE_API_KEY` or `JUICE_AI` |

After you change any tool, run `./scripts/check.sh` (format, clippy, tests). Then run this from the main checkout (`~/Development/wa-skills`). The links point at the checkout you run it from, so a worktree's links break when the worktree is removed.

```sh
python3 scripts/sync_agents.py
```

It writes the core `AGENTS.md` and every tool `AGENTS.md` into a managed block in Codex's `~/.codex/AGENTS.md`, Claude Code's `~/.claude/CLAUDE.md`, Gemini CLI's `~/.gemini/GEMINI.md`, and Goose's `~/.config/goose/AGENTS.md`. Then it runs `scripts/install_rust.sh` and every `tools/<name>/install.sh`, which install Rust, Codex, surf, Cua Driver and researchbuddy only when they are missing, and print any step left for a person (the surf Chrome extension, Cua Driver permissions, `codex login`). Then it runs `cargo build --release` and links each Rust tool from `target/release` into `~/.local/bin`, and each skill folder (`<name>/SKILL.md` and `tools/<name>/SKILL.md`) into `~/.agents/skills`. It never replaces a real file or folder with a link; it prints `skipped` instead.
