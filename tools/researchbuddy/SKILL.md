---
name: researchbuddy
description: Run long, source-backed research reports that need many searches and a synthesis with the researchbuddy CLI.
---

# Deep research

For a source-backed research report that needs many searches and a synthesis, use ResearchBuddy. For a quick fact or doc lookup, use `exa-search`.

```sh
researchbuddy start "<research question>" --json   # returns at once with the run id
researchbuddy watch --timeout 900                   # or: researchbuddy status --json
researchbuddy followup "<question about the finished run>"
```

Run `researchbuddy doctor` first when a run fails.
