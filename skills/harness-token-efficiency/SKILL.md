---
name: harness-token-efficiency
description: Lower the token cost per completed task of an LLM agent or agent harness without losing quality, across the system prompt, tool schemas, prompt caching, tool output, compaction, subagents and model mix. Use when the user asks to make an agent cheaper, cut tokens or context, improve cache hits, or audit how an agent's requests are built.
---

# Harness token efficiency

- **Objective:** lower price-weighted token cost per completed task.
- **Constraint:** no measurable drop in task quality.

Measure per task. Each turn sends the prefix and the conversation again, so a change that shrinks each request but adds turns can cost more. Weight tokens by price: output, uncached input and cached input cost very different amounts.

## Principles

1. Change what the harness sends. Do not tell the model to save tokens or do less; that makes it avoid hard work and stop early.
2. Describe tools and the environment plainly. Capable models need few commands. Instruct on what the model cannot know, and on problems seen in real transcripts.
3. Keep in static context only what most turns need. Make the rest easy to find on demand.
4. Expect removals to win: guards for older models, coordination steps that became bottlenecks, and prompts for behavior the model now has by default.
5. Let real usage decide. Evals are a fast proxy that leans toward hard problems.

## 1. Map and measure

Find where requests are assembled, how tool results and history are kept, how subagents start, and what logging and evals exist. Read the provider's current docs for caching rules (breakpoints, lifetime, minimum length) and prices; do not use remembered values.

If usage per request is not recorded by billing type with cache hits, add that first.

Then take a few real requests, from logs or representative tasks, and read them as sent. Duplicates, changing values in the prefix and blocks in the wrong order show up only there. Produce:

- cost share by source (system prompt, tools, skill and rule descriptions, user messages, file reads, search, command output, history, summaries, subagents) and billing type
- static tokens per request, cache hit rate, and turns per task
- for each tool, the share of runs that use it and its error rate

Rank opportunities by share of spend × fraction removable ÷ quality risk.

When the harness is a closed product (Claude Code, Codex, Goose), you control only instruction files, skills, MCP servers, hooks, subagent prompts and the output of your own tools. Limit the work to those and say what you could not measure.

## 2. Change

Read [references/levers.md](references/levers.md) for the layers that rank highest. Each section stands alone.

| How | Changes |
|---|---|
| Directly, one commit each that can be reverted | token and cache telemetry; stable serialization and tool order; changing values moved out of the cached prefix; explicit cache breakpoints; large outputs written to files; reasoning items passed back; fixes for recurring tool errors |
| Behind a flag, then tested | system prompt edits, tools loaded on demand, output formats, compaction, subagent prompts |
| Proposal only | which models run, routing, default reasoning effort, how work is split across agents |

If the user asked only for an audit, make no changes; report them all as proposals.

## 3. Validate

- **Offline:** run the same realistic tasks before and after, phrased the way users write, several runs per task. Compare success, cost per task, tokens, turns and tool errors.
- **Online, when there are users:** A/B test each change or small bundle. The main metric is cost per completed task. Guard task success, tool errors, latency, turns and cache hit rate.
- Ship when cost drops and no guard metric gets worse beyond noise. Record results that showed no effect.

## Traps

- Truncating tool output, which loses data the agent then has to find again.
- Dropping reasoning items to save input tokens.
- Dates, IDs or a changing tool order in the cached prefix.
- Loading on demand a tool the model needs on the first turn or calls even when it is absent.
- Forcing a terser output format than the model was trained on.
- Switching models in the middle of a conversation, which discards the cache.
- Judging by raw tokens, by single requests or by evals alone.

## Report

1. The harness map and baseline, with the largest sources first.
2. Ranked changes: layer, change, estimated savings and how you estimated them, quality risk, validation and rollback.
3. Changes made. For a system prompt edit, give the diff and mark each line keep, rewrite, delete or move, with the reason.
4. The test plan for changes behind flags.
5. What you could not find or measure.

Adapted from [Eric Zakariasson's harness prompt](https://x.com/ericzakariasson/status/2102853511637774551).
