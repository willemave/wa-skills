---
name: researchbuddy
description: Run long, source-backed research reports that need many searches and a synthesis with the researchbuddy CLI.
---

# Deep research

For a source-backed research report that needs many searches and a synthesis, use ResearchBuddy (Rust CLI). Pass `--domain` explicitly (`services`, `product`, `dining`, `tech`, `science`, `business`, or `general`) to route Exa categories, Reddit, Hacker News (`tech`), and media budgets. It searches up to 100 URLs across 10 lanes by default, uses Codex (`gpt-6.2-sol` / `gpt-6.1-terra`) by default or Claude (`opus` / `sonnet`) when `AGENT_EXEC_PATH=claude`, and loads keys from `~/.researchbuddy/.env` or process env. For a quick fact or doc lookup, use `exa-search`.

```sh
researchbuddy start "<research question>" --domain <services|product|dining|tech|science|business|general> --json
researchbuddy watch --timeout 900                   # or: researchbuddy status --json
researchbuddy followup "<question about the finished run>"
```

Run `researchbuddy doctor` first when a run fails.
