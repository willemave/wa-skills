---
name: oracle-fable
description: Use Claude Code CLI with the Fable model as an oracle for comprehensive code review, debugging, architecture analysis, plan validation, or an independent second opinion. Use when the user asks to consult Claude, Fable, an oracle, or another model.
---

# Claude Fable Oracle

Use Claude Code with the `fable` model as an independent technical oracle. Give Fable all access and context to investigate the full problem rather than limiting it to a small, preselected collection of files.

Treat Fable’s conclusions as advisory, but weigh them heavily, it is smart. Verify important claims.

## Workflow

1. Run Claude Code from the primary repository or directory relevant to the problem.
2. Give Fable the complete problem statement, observed behavior, errors, constraints, prior investigation, and desired outcome.
3. Let Fable use its normal tools, including Bash, file search, repository inspection, documentation lookup, and other configured tools.
4. Add every relevant repository, worktree, configuration folder, shared package, or adjacent project with `--add-dir`.
5. Allow Fable to inspect the full relevant scope, including project instructions, architecture documentation, git state, diffs, tests, call sites, dependencies, generated artifacts, and sibling implementations.
6. Use `--effort high` for the oracle pass.
7. Use plan mode so Fable can investigate with tools without editing the checkout.
8. Compare Fable’s findings with the primary investigation and resolve disagreements using direct evidence.

Do not use `--bare`, disable tools, or artificially restrict Fable to a narrow file list. Do not grant write permission merely to perform an oracle review.

## Bash Examples

Run against the complete current repository:

```bash
cd /path/to/repository

claude -p \
--model fable \
--effort max \
--permission-mode plan \
--tools default \
"Investigate this problem comprehensively. Use your tools to inspect the repository, project instructions, architecture, git state, relevant implementation, tests, and supporting evidence before reaching a conclusion: <problem>"
```

Include additional repositories or shared folders:

```bash
cd /path/to/primary-repository

claude -p \
--model fable \
--effort max \
--add-dir /path/to/shared-package /path/to/related-repository /path/to/relevant-config \
--permission-mode plan \
--tools default \
"Investigate the full scope of this problem across every available directory. Inspect all relevant code, configuration, documentation, history, tests, and runtime evidence: <problem>"
```

Include current git state directly when it is central to the question:

```bash
cd /path/to/repository

{
printf '%s\n\n' "Investigate this problem comprehensively: <problem>"
printf '%s\n' "Current git status:"
git status --short
printf '%s\n' "Current unstaged diff:"
git diff --no-ext-diff
printf '%s\n' "Current staged diff:"
git diff --cached --no-ext-diff
} | claude -p \
--model fable \
--effort max \
--permission-mode plan \
--tools default
```

For a repository plus a detached worktree:

```bash
cd /path/to/active-worktree

claude -p \
--model fable \
--effort max \
--add-dir /path/to/main-checkout \
--permission-mode plan \
--tools default \
"Analyze the problem using both the active worktree and main checkout. Inspect their instructions, branches, diffs, implementation, tests, and relevant history: <problem>"
```

If Claude Code is unavailable or the `fable` model fails, report the exact CLI error instead of silently substituting another model.