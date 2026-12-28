# Wave Skills

Willem's shared agent skills, guidance and CLI tools.

## Skills

Each skill is a folder at `skills/<name>/SKILL.md`. A skill that documents a CLI sits with its tool, at `tools/<name>/SKILL.md`. Edit skills here; the sync links each folder into `~/.agents/skills`, which Codex and Claude Code read.

[Skill evals](evals/README.md) pair sample requests with pass criteria for design, engineering and writing.

## Agent guidance and CLI tools

`AGENTS.md` holds the core guidance. Each folder under `tools/` adds one CLI:

| Tool | What agents use it for | Built from |
|---|---|---|
| `tools/exa-search` | Public web search through Exa | Rust, this repo |
| `tools/x-cli` | Read X: search, posts, threads, users, timelines | Rust, this repo |
| `tools/reddit-cli` | Search and read Reddit | Rust, this repo |
| `tools/notes-cli` | Read, search and edit Apple Notes on this Mac (JXA over `osascript`) | Rust, this repo |
| [`tools/juice`](tools/juice/README.md) | Designed HTML pages from a brief (Juice API) | Rust, this repo |
| `tools/codex-image` | Raster images on the ChatGPT subscription (runs `codex exec`) | Rust, this repo; needs `codex login` with ChatGPT |
| `tools/researchbuddy` | Long, source-backed research runs | Homebrew tap `willemave/researchbuddy` |
| `tools/cua-driver` | Native desktop apps and logged-in browser tasks | Cua Driver installer; grant its macOS permissions |

A tool folder can hold:

- `AGENTS.md`: short guidance that goes into every agent's global instructions.
- `Cargo.toml` and `src/`: a Rust CLI in this repo's workspace. Its binary has the folder's name.
- `SKILL.md`: detailed instructions loaded on demand; the folder is linked into `~/.agents/skills`.
- `install.sh`: installs a third-party dependency when its command is missing or too old for the guidance. The sync runs every one.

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

It writes the core `AGENTS.md` and every tool `AGENTS.md` into a managed block in Codex's `~/.codex/AGENTS.md`, Claude Code's `~/.claude/CLAUDE.md`, Gemini CLI's `~/.gemini/GEMINI.md`, Goose's `~/.config/goose/AGENTS.md`, and Pi's `~/.pi/agent/AGENTS.md`.

The `pi` command reads that last file itself. Buzz's Pi agents don't, so the sync also links the package in [`pi/`](pi/durable.ts) into `~/.pi/agent/local-packages` and lists it in `~/.pi/agent/settings.json`. It adds the file to every Buzz Pi agent's system prompt. Restart Buzz once after the package is first listed; later guidance edits need no restart.

Then it runs `scripts/install_rust.sh` and every `tools/<name>/install.sh`, which install Rust, Codex and Cua Driver when they are missing, install or upgrade researchbuddy when it lacks `start --domain`, and print any step left for a person (Cua Driver permissions, `codex login`). Then it runs `cargo build --release` and links each Rust tool from `target/release` into `~/.local/bin`, and each skill folder (`skills/<name>` and `tools/<name>`, when it has a `SKILL.md`) into `~/.agents/skills`. It never replaces a real file or folder with a link; it prints `skipped` instead.

## Machine profiles

Shared guidance, including design-taste, applies everywhere. Put private additions in
`~/.config/wa-skills/work.md` and run `python3 scripts/sync_agents.py --work`.
Use `--home` to remove those additions from the managed blocks. Sync remembers
the selected profile on this machine and defaults to home on a new machine.
Add `--guidance-only` to skip tool builds and skill installation.
