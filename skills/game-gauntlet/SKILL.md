---
name: game-gauntlet
description: Improve a playable game through repeated playtests, real reference footage, parallel builders and independent blind A/B judging. Use when asked to run a game gauntlet, 1000x a game or push gameplay and presentation toward a named benchmark.
---

# Game gauntlet

Orchestrate the work until the game beats a concrete benchmark or the agreed budget runs out. Give the user a playable improvement early and keep the best working build available throughout.

Example invocation

> /game-gauntlet Improve the sense of speed in this downhill racer. Compare against real downhill footage, keep steering precise and hold 60 fps on my laptop. Spend three rounds.

## Set up a fair test

1. Read project instructions, find the run and test commands, launch the game and play a complete loop. Include failure and restart. If it won't run, fix the smallest blocker first. Record the starting revision, device, viewport, seed, inputs and a short baseline clip. Preserve the user's edits.
2. Find relevant real footage using available search and media tools. Prefer the user's references or first-party gameplay. Inspect the actual sequence and record its source URL and time range. Match action, camera, duration and difficulty. Use the footage for comparison only. Build original art, audio and mechanics.
3. Choose the weakest moments. Write one observable question per moment and fix the acceptance criteria before editing. For the racer, ask which clip makes acceleration clearer while keeping the next turn readable. Separately measure input response, missed turns and frame times on the same route. A video alone cannot establish control feel.
4. Respect the user's budget. Otherwise start with three rounds total, at most two concurrent builders and one fresh judge per comparison. Reserve time for integration and a final playthrough. Report the target, budget and first playable checkpoint.

## Run each round

**Build.** Use persistent Codex sessions when available and permitted. Honor explicit model choices and report any unavailable capability. Equip builders with the playable build, controls, capture tools and vision input. Check they can actually act and inspect the result. Use timed frame sequences when video input is unavailable. Divide independent work such as camera motion and sound between builders when resources allow. Assign exclusive files or isolated worktrees. Keep shared integration with the coordinator.

Give each builder this brief, filling in the brackets.

> Play [scenario]. Improve [observable outcome] toward [reference segment] within [owned scope]. Preserve [constraints]. Choose your approach. Replay the same inputs and test boundary cases. Return the patch, replay instructions, before and after evidence, measurements and anything still weak.

**Compare.** Recapture the candidate yourself. Match framing, playback speed, resolution, audio conditions and clip lengths. Randomize A/B order for each comparison. Strip revealing filenames and metadata. Keep the key outside the judge's workspace. Use a fresh read-only judge with no inherited conversation, project access, source labels or builder rationale. Give it only the anonymous media and this prompt.

> Which sample better achieves [question]? Inspect both through [critical moment]. Return A, B, tie or insufficient evidence. Cite timestamps and concrete observations for both. Identify the biggest defect in the weaker sample and one thing worth preserving. Flag any clue that reveals origin or makes the comparison unfair.

**Decide.** Reveal the key after the verdict. Redo compromised comparisons. A tie or insufficient evidence never counts as a win. Check gameplay, tests and performance independently. Compare against the best local build as well as the external target. Keep a measurable improvement even when the reference still wins, provided it passes the constraints. Leave regressions out of the integrated build. Send the most important remaining defect to the same builder for the next round.

For example, suppose the racer has a 16.7 ms p95 frame-time limit. If the judge prefers the new motion effects but p95 reaches 22 ms, keep the old build and ask the builder to reduce the effect cost. If the next build hits 15 ms and improves turn readability over baseline but loses to the reference, share that checkpoint and continue.

**Show progress.** After every accepted change, refresh a local playable preview and share its location, the change, the verdict and one measurement. Publish externally only when authorized. Keep a short record of each round with revision, scenario, evidence paths, verdict, checks and next action.

## Finish honestly

Play the integrated game from launch through restart. Test interactions between changes and repeat the blind comparison on a fresh representative sequence. Claim a win only for tested criteria that beat the reference and passed all checks. Stop on success, budget exhaustion or two consecutive rounds without improvement. Report the best playable build, evidence, outstanding gaps and the next experiment.

If independent judging is unavailable, run a measured solo pass and label it unblinded. If reference footage is inaccessible, compare to the recorded baseline and label the external benchmark unverified. If you cannot play or inspect the build, state exactly which checks remain open. Never fabricate a playtest, agent or verdict.

Inspired by [Matt Shumer's post](https://x.com/mattshumer_/status/2132208873868292126), [his guide](https://somethingbig.ai/gauntlet-loop) and [the original prompt](https://github.com/mshumer/Claude-of-Duty/blob/main/prompt.md).
