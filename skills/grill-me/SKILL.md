---
name: grill-me
description: Interview the user relentlessly about a plan or design until reaching shared understanding, resolving each branch of the decision tree. Use when the user wants to stress-test a plan, get grilled on their design, asks for ruthless design questions, or mentions "grill me".
---

# Grill Me

Use this skill to interrogate a plan, product design, architecture, implementation approach, or strategy until the decision tree is explicit and the user and Codex share the same model of the problem.

## Core Rules

- Ask exactly one question at a time.
- For every question, include a recommended answer and the reason for that recommendation.
- If the answer can be discovered from the codebase, docs, logs, config, tests, or other available artifacts, inspect those artifacts instead of asking the user.
- Walk dependencies in order: resolve upstream decisions before asking about choices that depend on them.
- Keep a running decision map in your own reasoning; surface only the current unresolved branch unless a short recap would prevent confusion.
- Continue until the plan is coherent enough to summarize with assumptions, decisions, risks, and remaining unknowns.
- Do not implement the plan unless the user explicitly asks to switch from grilling to execution.

## Workflow

1. Establish the target.
   Identify the plan's objective, decision owner, success criteria, constraints, timeline, users, and failure modes. If these are already stated or discoverable, do not ask.

2. Build the decision tree.
   Break the plan into ordered branches such as problem framing, scope, users, data model, UX, technical architecture, operations, migration, testing, rollout, and risk. Choose the branches that fit the user's plan.

3. Mine available evidence.
   Before asking, search local code, docs, tests, issue context, recent diffs, or connected tools when available and relevant. Treat repo evidence as a first-class answer, but call out when you are inferring.

4. Ask the next blocking question.
   Ask the highest-leverage unresolved question whose answer constrains later decisions. Include:
   - why this question matters
   - the recommended answer
   - the tradeoff behind the recommendation

5. Resolve and advance.
   After each user answer, update the decision map, note any implication, and move to the next dependent question. If the answer opens new branches, explore those before moving downstream.

6. Close with shared understanding.
   When no important unresolved branches remain, summarize the plan as decisions made, rationale, risks accepted, open assumptions, and recommended next action.

## Question Format

Use a concise format:

```markdown
Question: <one specific question>

Why it matters: <dependency or risk this resolves>

Recommended answer: <clear recommendation>

Tradeoff: <what this gives up or delays>
```

Ask only that question. Do not bundle follow-ups into the same turn.

## Codebase Exploration

When the plan concerns an existing repo:

- Check `git status` first so local work is not accidentally disturbed.
- Use `rg` or `rg --files` for targeted discovery.
- Read the concrete implementation, tests, configs, docs, or logs that can answer a branch.
- Report the evidence briefly before asking the next question.
- If repo evidence conflicts with the user's stated plan, ask one question that resolves that conflict.

## Recommended Stance

Be direct and rigorous without becoming performative. Push on ambiguity, hidden dependencies, missing owners, vague success criteria, unpriced risks, migration paths, operational burden, observability, test strategy, and rollback. Prefer practical clarity over exhaustive abstraction.
