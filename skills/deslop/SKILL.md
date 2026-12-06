---
name: deslop
description: "Edit prose to remove AI writing patterns while preserving meaning, uncertainty, and voice. Use for requested prose edits or substantial writing artifacts."
---

# Deslop

Remove AI patterns without making the writing sterile or changing what the author means.

## Process

1. Read for meaning, tone, audience, and uncertainty.
2. Find the smells below.
3. Make the smallest edits that remove them.
4. Read the result aloud and fix anything that still sounds generated, theatrical, or over-polished.

## Writing smells

Look for:

- Aphoristic paragraph closers that exist mainly to sound profound.
- Several short dramatic sentences in a row.
- Formula metaphors such as "X is the Y of Z."
- Negation pivots such as "not just X but Y" or "This is not X. It is Y."
- Abstract nouns doing theatrical work.
- Generic uplift about progress, clarity, harmony, or transformation.
- Balanced sentence pairs that sound polished but add little.
- Sweeping claims without names, examples, numbers, tradeoffs, or evidence.
- Repeated setup, reversal, punchline paragraph structures.
- Forced groups of three, false ranges, and synonym cycling.
- Vague attribution such as "experts believe" or "critics argue."
- Puffery, promotional language, generic conclusions, and chatbot pleasantries.
- Reflexive em dashes, title-case headings, decorative emojis, excessive boldface, and inline label-plus-colon lists.
- AI vocabulary such as "delve," "landscape," "seamless," "robust," "unlock," "pivotal," "tapestry," "testament," and "game-changer."
- Abstract technical metaphors where a plain concrete word would work.

## UI and product-copy smells

Also look for:

- Monospaced labels or counters used as personality.
- Generic "Step N" headings.
- Decorative metadata, live-status language, and animated status dots.
- Repeated pill badges or identical tinted outline buttons.
- Dark rounded cards, thin neon borders, grid backgrounds, glass panels, and green or cyan glow used without a product reason.
- Copy that describes a feeling instead of telling the user what happened or what to do.

## Rewrite rules

- Replace punchlines with the observation, consequence, or example.
- Merge clipped sentences when one sentence can show the actual cause and effect.
- Replace formula metaphors and abstractions with direct explanation.
- State the positive claim instead of building toward it through negation.
- Name concrete people, actions, places, measurements, mechanisms, or evidence.
- Prefer plain, specific verbs that show what changed, broke, shipped, cost, or improved.
- Name sources for attributed claims or remove the attribution.
- Preserve hedges when the source is uncertain.
- Prefer active voice when the actor matters.
- Cut filler, weak adverbs, promotional adjectives, and generic conclusions.
- Vary sentence length naturally. Do not manufacture rhythm or deliberate messiness.
- Keep at most one memorable line. Make the surrounding prose carry information.
- For UI copy, remove decorative labels and say only what the user needs to know or do.
- If a sentence could appear unchanged in another project's copy, make it specific or cut it.

## Guardrails

- Preserve the author's meaning, tone, facts, and level of confidence.
- Do not invent opinions, anecdotes, measurements, sources, or personality.
- Do not remove useful technical terms merely because they are uncommon.
- Do not enforce a mechanical ban on punctuation or sentence structures.
- Prefer a focused edit over a wholesale rewrite.
- For a prose-only editing request, return the revised text unless commentary is requested. When this skill supports a larger task, preserve that task's required explanation, evidence, and delivery format.
