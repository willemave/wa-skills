---
name: brainstorming
description: Structured design dialogue that explores context, asks one question at a time, uses creative-mode lenses for idea generation, compares approaches, and writes a validated design spec before implementation. Use when a request needs requirements discovery, scope clarification, creative exploration, or a design gate before coding, scaffolding, or other implementation work.
---

# Brainstorming Ideas Into Designs

Turn an idea into a clear design and spec before anything is built.

## When To Use

Use this skill for new features, unclear requests, UI changes, multi-step workflows, or any task where assumptions need to be surfaced before implementation. If the request spans multiple independent systems, decompose it first.

## Workflow

1. Explore the current project context: read relevant files, docs, and recent changes.
2. Ask one clarifying question at a time. Focus on purpose, constraints, and success criteria.
3. If upcoming questions depend on mockups, diagrams, or layout choices, offer the visual companion in its own message before any other brainstorming.
4. Choose a creative mode deliberately before proposing options:
   - Combinatorial: combine existing ideas, tools, flows, or patterns into something new.
   - Exploratory: map plausible variants inside the current domain, constraints, and rules.
   - Transformational: challenge the domain assumptions or rules to find a radically different direction.
5. Propose 2-3 approaches with tradeoffs. Lead with the recommendation and explain why.
6. Present the design in sections sized to the complexity of the task. After each section, ask if it looks right so far.
7. Write the validated design to `docs/initiatives/YYYY-MM-DD-<topic>-design.md` unless the user asks for a different location.
8. Self-review the spec for placeholders, contradictions, ambiguity, and scope creep. Fix issues inline.
9. Ask the user to review the written spec before moving on.
10. Hand off to implementation planning.

## Creative Modes

Use Margaret Boden's three creative thought modes as a lightweight steering tool during ideation:

- Combinatorial creativity: ask what existing ideas, constraints, UI patterns, workflows, APIs, or user behaviors can be recombined.
- Exploratory creativity: ask what useful alternatives exist within the current product, technical, business, or aesthetic rules.
- Transformational creativity: ask which rule, assumption, category, or constraint could be changed to unlock a better class of solution.

Do not force all three modes into every session. Use them when the user asks for ideas, options, product direction, UX concepts, architecture alternatives, or when the first obvious answer feels too narrow. If the user needs a pragmatic implementation spec, use the modes to widen the option set briefly, then converge.

## Rules

- Do not code, scaffold, or implement before the design is approved.
- Keep to one question per message.
- Prefer multiple-choice questions when practical.
- If the task is too large for one spec, help break it into smaller sub-projects.
- Stay aligned with the existing project structure and avoid unrelated refactors.
- Use the visual companion only for genuinely visual questions; keep text-only brainstorming text-only.
- Name the chosen creative mode when it meaningfully shapes the options; otherwise keep it implicit.

## Visual Companion

Use the browser-based companion only when a question is genuinely visual, such as mockups, wireframes, layout comparisons, or architecture diagrams.

Offer it as a standalone message with no other content. If the user accepts, use the browser for visual content only. Keep scope questions, tradeoffs, and other conceptual prompts in text.

If the user declines, continue text-only. Acceptance does not mean every follow-up must use the browser.

Keep it lightweight:
- Use it sparingly because it can be token-intensive.
- Prefer it when seeing the option is materially better than reading about it.
