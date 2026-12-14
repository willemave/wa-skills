---
name: super-charge
description: Run an iterative improvement loop on code, products, designs, writing, research, games or other work. Use when the user invokes super-charge, asks for a gauntlet loop or wants repeated independent comparisons against a benchmark.
---

# Super-charge

Take a piece of work, find where it falls short, improve it and prove the difference. Keep the best verified version available throughout. The builder never awards itself a win.

> /super-charge Make this onboarding guide easier for a new developer to follow. They should get a working example in under five minutes from a clean checkout.

## Set the bar

1. Identify who will use the result, what they need to accomplish and which constraints must hold. Read relevant project guidance and use the appropriate domain tools and skills. Infer sensible defaults from the work. Ask only when a missing decision would change the outcome.
2. Try the current version as its intended user would. Save a reproducible baseline and preserve existing edits. For a new task, produce a complete first draft to serve as the baseline.
3. Choose a credible comparison. Prefer the user's benchmark, then a relevant example you can actually inspect, then the baseline. Record the source and what makes it comparable. Keep a separate, unseen example or scenario for the final check when possible.
4. Pick the most consequential weakness. Define one question a judge can answer, the evidence needed and the constraints that disqualify a candidate. Set these before editing. For a fully measurable task, let a reproducible test decide.
5. Honor the user's time, cost and round limits. Otherwise start with three rounds and up to two concurrent builders. Reserve time for integration and verification. Share the target and the first planned check.

## Choose evidence that fits the task

| Work | Compare under matched conditions | Verify separately |
| --- | --- | --- |
| Code or data pipeline | Same workload, environment and repeated measurements | Correctness on edge cases, resource use and compatibility |
| Product or design | Same user journey on the same device and viewport | Completion, error recovery, keyboard access and responsiveness |
| Writing | Same reader, purpose and length budget. Ask what action the reader would take | Facts, required caveats, voice and links |
| Research | Same decision and evidence cutoff. Ask which conclusion the evidence supports | Trace claims to primary sources, check contradictions and uncertainty |
| Game | Play the same sequence and compare matched clips with relevant gameplay footage | Input response, frame times, failure and restart |

## Run a round

**Build.** Give each builder a specific outcome and freedom to choose the implementation. Use persistent sessions where available and authorized. Parallelize independent components with separate edit scopes. Keep integration with one coordinator. Give builders the tools to inspect and exercise their own work.

> Improve [outcome] for [audience] within [scope]. Inspect [baseline] and [reference]. Preserve [constraints]. Deliver the actual change, reproduction steps, evidence and the most important remaining weakness.

**Judge.** Reproduce the result independently. For qualitative comparisons, randomize A/B order and remove identifying labels, metadata and author commentary without hiding evidence the judge needs. Keep the answer key private. Use a fresh read-only judge with no inherited builder context for each comparison. Share only the task, criteria and anonymous samples.

> Which sample better achieves [outcome] under [conditions]? Choose A, B, tie or insufficient evidence. Cite a specific observation from each sample. Name the most important defect and one strength to preserve. Flag anything that reveals origin or makes the comparison unfair.

**Decide.** Record the verdict before revealing identities. Repeat compromised comparisons. Check every hard constraint. A preferred rewrite that drops a required warning fails. A faster implementation that changes results fails. Keep a verified improvement over the best local version even if the external benchmark still wins. Ties and missing evidence do not establish a win.

**Iterate.** Show the strongest accepted version early with a preview, excerpt or measured result. Record the version, comparison, checks and next weakness. Feed the highest-impact remaining defect back to the builder. Publish or deploy only when authorized.

## Finish

Stop when the goal is met, the budget runs out or two consecutive rounds yield no improvement. Recheck the integrated result end to end, using the held-out case when available. Deliver the best verified version, the evidence for what improved, remaining limitations and the next useful experiment.

If delegation is unavailable, work sequentially and label self-review as unblinded. If the reference is unavailable, report only the comparison to the baseline. If a required check cannot run, label the candidate unverified. Never claim a test, independent verdict or benchmark win without evidence.

Adapted from [Matt Shumer's post](https://x.com/mattshumer_/status/2132208873868292126), [his Gauntlet Loop guide](https://somethingbig.ai/gauntlet-loop) and [the original prompt](https://github.com/mshumer/Claude-of-Duty/blob/main/prompt.md).
