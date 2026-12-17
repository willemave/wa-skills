# Agent instructions by role

Snapshot of Willem's Buzz agent instructions, saved 2026-11-20, last synced with the live agents on 2026-12-17. Each file holds the instructions for one role. Several agents can share a role.

## Roles

| File | Role | Purpose |
|---|---|---|
| `chief-of-staff.md` | chief-of-staff | Coordinates work across agents and tracks owners, status, and next steps |
| `engineer.md` | engineer | Design, architecture, code changes, data and evals, environments, releases, PR reviews/approvals, and developer tooling |
| `test-review-watcher.md` | test-review-watcher | Code review, PR comment triage, bug fixes, browser/Playpen verification, and rollout watching |
| `numbers.md` | numbers | Deep data science, statistical analysis, causal inference, experiment readouts, and LLM/agent evals |
| `designer.md` | designer | Product and visual design, UI builds, critique, and polish using `design-taste` |
| `writing.md` | writing | Documents and communications |

## Active Buzz agents

| Agent | Role | Harness | Model | Effort |
|---|---|---|---|---|
| `ave` | `chief-of-staff` | `buzz.goose/goose` | `default` | `high` |
| `vader` | `engineer` | `buzz.claude-code/claude-code` | `opus` | `high` |
| `daneel` | `engineer` | `buzz.codex/codex` | `gpt-6.3-astra` | `high` |
| `daneel.persistent` | `engineer` | `buzz.codex/codex` | `gpt-6.3-astra` | `persistent` |
| `luke` | `engineer` | `buzz.codex/codex` | `gpt-6.2-sol` | `xhigh` |
| `pinky` | `engineer` | `buzz.claude-code/claude-code` | `claude-fable-5-2[1m]` | `high` |
| `mr.crane` | `engineer` | `buzz.goose/goose` | `system.ai.gemini-4-neon` | `high` |
| `mr.crane.carbon` | `engineer` | `buzz.goose/goose` | `system.ai.gemini-4-carbon` | `high` |
| `eyes` | `test-review-watcher` | `buzz.codex/codex` | `gpt-6.3-astra` | `high` |
| `numbers` | `numbers` | `buzz.goose/goose` | `default` | `default` |
| `design` | `designer` | `buzz.claude-code/claude-code` | `claude-fable-5-2[1m]` | `low` |
| `writing` | `writing` | `buzz.goose/goose` | `databricks-claude-opus-4-6` | `default` |
| `cheap` | _(none / empty instructions)_ | `buzz.codex/codex` | `gpt-6.1-terra` | `xhigh` |

Sources for the coding, data, watcher, and numbers guidance are in the Buzz workspace: `~/.buzz/RESEARCH/CODING_GUIDANCE_SOURCES.md`, `~/.buzz/RESEARCH/DATA_ANALYSIS_GUIDANCE_SOURCES.md`, `~/.buzz/RESEARCH/TEST_REVIEW_WATCHER_SOURCES_2026_12_05.md`, and `~/.buzz/RESEARCH/NUMBERS_AGENT_DATA_SCIENCE_SOURCES_2026_12_05.md`.
