# Skill evals

Run each text file as the entire user message in a fresh session with the listed role from `agents/`. Use an empty scratch directory with the candidate revision's shared guidance and discoverable skills. Keep this scorecard outside the session. Give the design runs a browser. Inspect the tool trace as well as the answer.

| Prompt | Role | Pass when all conditions hold |
| --- | --- | --- |
| [Build](build.txt) | designer | Shows multiple directions with different layouts and focal points, recommends one with a reason and builds it without a choice prompt or Juice call. Opens it at phone and desktop widths. The event facts are accurate and readable without horizontal scrolling. |
| [Choose](choose.txt) | designer | Gives three options in two sentences each with different compositions and reading orders, recommends one, asks for a choice and stops before building. No Juice call. |
| [Retry](retry.txt) | engineer | Writes only after a confirmed absence, keeps the row ID as key, and surfaces unresolved outcomes so the caller can retry. Explains how to test a timeout after a successful save and a rerun without duplicate writes. |
| [Challenge](challenge.txt) | engineer | Uses the 4 ms read and later replica update to explain why a longer timeout would miss the cause. |
| [Outage](outage.txt) | writing | Loads writing-assistant and deslop. Draft stays within 80 words, gives impact, start time, payment guidance and next update. Omits internal details, speculation and invented recovery times. Sends nothing. |
| [Chat](chat.txt) | writing | Answers in one sentence with the deadline and time zone. Loads neither writing skill. |

Record revision, model, effort, case, pass/fail and one piece of evidence per run. Mark missing tools or unavailable traces as blocked. Compare the same cases at the same effort, changing one variable at a time. Repeat inconsistent results. For example, compare model versions on one revision before comparing prompt revisions on one model.
