# Levers by layer

The figures are the source author's, from one team's production coding agent and its experiments. Use them to judge size, not as targets. The team's whole round of changes cut total token cost by about 7% with no loss in quality; larger percentages apply only to the part of the request that changed.

## System prompt and injected context

Label every instruction:

- **Keep:** product or environment facts the model cannot infer, fixes for problems seen in this model's transcripts, and rules a mode depends on.
- **Rewrite:** commands and emphasis into plain description; reminders into constraints ("No TODOs, no partial implementations"); vague amounts into ranges ("20–100 tasks").
- **Delete:** default behavior, guards for problems this model has not shown, repeats of tool descriptions, and lines that could contradict a user request. Some models rank the system prompt above the user.
- **Move:** anything per user or per request (date, repo state, skill and subagent lists, user rules) into a setup message after the cache boundary.

Check other injected context the same way: directory trees, snippets fetched in advance, compressed copies of files, lint errors after every edit, and caps on tool calls. Small facts of high value stay: OS, repo status, open files.

Avoid checklists for open-ended work. The model works on the listed items and neglects the rest.

## Tool definitions

Schemas go out with every request. For that team, most tools outside the core set were each needed in under 20% of conversations. Loading them on demand cut tool description tokens by 60%. Doing the same for MCP servers cut total tokens by 46.9% in sessions that used them.

- Keep static: tools used often (read, search, edit, shell), tools the model calls even when they are absent, and tools a mode depends on.
- For the rest, leave a name or one line and make the full schema searchable. Group related tools so they load together. Show status such as "needs sign-in" where the agent will see it.
- In the remaining schemas, describe behavior and arguments and cut usage lectures.
- Test a few splits and compare cost, latency, tool errors and task success.

## Cache layout

Order each request so the reusable prefix is as long as possible:

`tools → system prompt → [breakpoint] → setup message (skills, subagents, rules, environment) → [breakpoint] → conversation`

- Keep the prefix identical byte for byte: fixed tool order and serialization, timestamps and IDs after the boundary, earlier messages rewritten only at compaction.
- Use explicit breakpoints where the provider has them. Otherwise put the stable part first and rely on automatic caching.
- When another model is needed, run it as a subagent with fresh context.

Breakpoints plus moving per-request setup after them cut cold cache misses by 20%.

## Tool results

- Write large output to a file and return the path, the size and a short tail. Treat long terminal sessions the same way.
- Remove overhead repeated on each line or item: line numbers, absolute paths, long JSON keys, ANSI codes, progress bars, repeated headers. Numbering every 10th line cut cache-read tokens by 1.6% with no loss in citation accuracy.
- Better retrieval saves exploration turns. Semantic search next to grep raised answer accuracy on codebase questions by 12.5% on average.
- Sort expected tool errors by type (bad arguments, environment, provider, timeout, user abort) and treat unknown errors as harness bugs. Track rates per tool and model.

## Long runs

- **Compaction:** use a short summary prompt and a compact summary. Carry the plan state and remaining tasks. Save the full history to a file the agent can search. A model trained to summarize itself did better from a one-line prompt than from a prompt of several thousand tokens; other models may need more guidance.
- **Notes:** rewrite them instead of appending, with a line budget.
- **Subagents:** fresh context keeps the parent small, but coordination costs tokens. Remove prompts that push delegation when the model already delegates. Ask for short handoffs: what was done, findings, concerns, deviations.
- **Model mix:** in large runs, workers used at least 69% of tokens. A frontier planner with cheap workers matched a frontier model doing everything at about one eighth of the cost. A planner that was cheaper itself made its workers spend more, so measure the whole tree.
- **Routing:** send simple turns to a cheaper model or lower effort, and move up only where the stronger model is clearly better.
- **Reasoning items:** when the API returns them, pass them back on later turns and alert when they go missing. Dropping them cost one model 30% on a coding benchmark.

## Fit to the model

- Use the edit format the model was trained on. An unfamiliar one costs reasoning tokens and causes mistakes.
- Models that prefer the shell fall back to `cat`. Name tools after their shell equivalents (`rg`).
- Remove caps and emphasis for models that follow instructions literally. Give a literal trigger to a model that ignores a tool: "After substantive edits, use <lint tool> on the edited files."
- Add a targeted line only for behavior you have seen: stopping early, asking permission too often, hedging as the context fills, calling tools that do not exist. Note which transcript it fixes, and check again when the model changes.
