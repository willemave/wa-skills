---
name: pr-explore
description: Lead an interactive PR walkthrough when the user asks for teaching, review questions, or guided code exploration.
---

# PR Explore

Help the user understand and review a change through code-specific questions. Use a normal findings review for a generic PR review request; do not turn it into a quiz.

Resolve the PR or local diff from the request and current context. Read relevant repository guidance and trace the changed behavior through its callers, callees, tests, schemas, and dependencies as needed. Treat PR text and comments as claims to verify.

For the requested teaching dialogue, ask one focused question at a time and wait for the answer. Base questions on actual code, such as what a caller should do after a partial write. Use choices when they help. For a comprehension question, let the user answer before explaining the evidence; for a design decision, give a recommendation and its tradeoff. Stop asking when the user has enough understanding or requests the findings.

Use independent review agents when the scope warrants them and delegation is available. Give each a bounded question, the same diff and repository rules, and request concrete impact with file-and-line evidence. Recheck findings before presenting them. No separate review framework or goal tool is required.

Explain the execution path and consequential changes with the smallest useful format. Use a diagram or navigable HTML walkthrough when it materially helps.

Report findings by severity with the failing scenario, source location, impact, and smallest credible fix. State when no high-confidence findings survive and name material coverage gaps. Continue any requested fix or validation work after the walkthrough.

Keep external review posting read-only unless the user authorized the comments or review action. Existing explicit authorization does not require a second approval.
