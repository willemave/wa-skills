---
name: agent-ready-repo
description: Audit a repository and improve it so coding agents can ship good work with less supervision, through better APIs, lint and CI gates, a way to run and check the app, and fewer agent rules. Use when the user asks to make a repo agent-ready, redesign its SDLC for agents, cut recurring agent mistakes or review comments, or audit its AGENTS.md, rules and skills. For a review of one diff, use strict-code-review.
---

# Agent-ready repo

Find out why agents need supervision in this repository and fix the cause in the repository itself. Agents copy the code they read, so the codebase is their memory. Tools that run the app are how they see whether a change works.

## Where a fix belongs

Put each recurring correction at the strongest level that can hold it:

1. **Architecture and APIs:** the right approach is the natural one, and the wrong one is hard to write.
2. **Types, linters and CI:** a precise anti-pattern fails the build.
3. **Agent rules and skills:** prose, for real judgment calls only. Agents can ignore it, and it goes stale.
4. **Review comments:** a correction that keeps coming back here belongs at a higher level.

## Mode

Take the mode from the request:

- **Audit** (default): read only. Report, then ask which slice to start.
- **Quick wins:** when the user asks you to implement, audit first, then do the tasks with the most leverage for the least effort.

Infer recent agent mistakes and painful subsystems from the repository when the user does not name them.

## Audit

Read the code, git history, CI and lint config, dev and test setup, and agent instructions. Support each finding with file paths, counts and examples. When a section has nothing worth doing, say so in one line.

### 1. The code agents copy

- Count suppressions (`eslint-disable`, `@ts-ignore`, `@ts-expect-error`, `#[allow(...)]`, `# noqa`, `type: ignore`), old workarounds and APIs that are easy to misuse. Report where they cluster.
- Trace recent mistakes to their source. Take them from the user, reverts and fixup commits, or repeated PR comments. Read the neighboring files an agent would have read, and name the example or API that misled it. Fix that example before you consider a new rule.
- Name the 3 to 5 old patterns most worth deleting, replacing with a cleaner API, or banning with a check.

### 2. How agents check their own work

- Find where an agent can edit code but cannot start the software, reach the changed behavior and see the result. Try the documented setup yourself where it is safe; a command in a README is a claim until it runs.
- Design one verification path for one feature that changes often: how an agent new to the repo starts the app, goes straight to the feature and captures evidence. Prefer a small CLI and a short map of features to entry points over long instructions.
- State what counts as proof here: screenshots or a recording of the flow for UI, golden input and output for a pipeline or compiler, telemetry queries after deploy for a service. Passing unit tests alone is not enough.

### 3. Where stronger checks pay off

- Look for flows with a lot of state (sync, notifications, billing, auth, queues) and intricate algorithms, where ordinary tests miss bugs. Skip CRUD and simple UI.
- For the best one or two, propose the lightest method that covers the risk. Start with property-based tests. Consider a model checker (TLA+, Alloy, P) for concurrent state machines, or a verifier (Kani or Verus for Rust, CBMC for C, Dafny, Lean) for a core algorithm. Add a statechart when it would make the behavior easier to review.

### 4. Agent rules and skills

- Read every instruction file in the repository (`AGENTS.md`, `CLAUDE.md`, `.cursor/rules`, skills, prompt docs). Flag rules that are stale, contradict each other, name deleted code, or repeat what a type or linter already enforces.
- Split the rest into rules to move up a level and rules that need prose.
- For 1 to 3 costly or doubtful rules, propose an ablation test: a few representative tasks run with and without the rule, several runs each, and the result that would delete it.

### 5. One small feedback loop

Propose one loop that fits the repository:

- **Report to evidence:** take in a bug report, reproduce it through the verification path, propose a fix with evidence, and check signals after release.
- **A narrow autonomous lane:** one internal tool or bounded subsystem where the risk is low and agents carry work through release. The user decides its release permissions.

Say how a repeated agent failure leads back to a deleted bad example, a tighter API or check, or a better verification tool.

## Report

Keep it short and cite files. Cover the five sections, then list the top 3 to 5 tasks by leverage against effort. Give each task its level (1 to 4), the evidence that would prove it worked, and its rough size. In audit mode, end by asking which slice to start.

## Implementation

- Before you change code, name the artifact that will prove the change worked. Produce it and show it when you finish.
- When you add a check, fix every existing violation and enforce it in CI in the same piece of work. If there are too many for one PR, split them by rule or directory and turn on the gate last. Leave no new suppressions behind.
- Add a rule in prose only when no API, type, lint rule or script can enforce it.
- Test a new CLI, script or feature map from a cold start: a fresh agent or a clean checkout, with only the written instructions. Confirm that it reaches the changed behavior itself and not something next to it.
- Keep each slice small enough to review, with behavior changes separate from cleanup.

Adapted from [Eric Zakariasson's SDLC prompt](https://x.com/ericzakariasson/status/2132605256504955043).
