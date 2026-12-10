---
name: deslop
description: "Edit prose to remove AI writing patterns while preserving meaning, uncertainty, and voice. Use for requested prose edits or substantial writing artifacts, not ordinary conversational answers."
---

# Deslop

Remove AI patterns without making the writing sterile or changing what the author means. Apply this skill to the requested prose; it does not authorize changes to visual design or application behavior.

## Process

1. Read for meaning, tone, audience, and uncertainty.
2. Find the smells below.
3. Make the smallest edits that remove them.
4. Reread the result once and fix anything that still sounds generated, theatrical, or over-polished.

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
- Stock openers and transitions: "In today's...", "It's worth noting", "Furthermore", "Moreover", "Moving forward", "At the end of the day", "In other words", "It goes without saying", "In order to".
- Engagement bait and hype: "Let that sink in", "Read that again", "Full stop", "This changes everything", "Supercharge", "Future-proof", "10x your productivity", "In the age of AI".
- Insider claims: "Here's the part nobody's talking about", "What nobody tells you", "Most people don't realize".
- Chatbot phrases and filler verbs: "I'd be happy to help", "Leverage", "Utilize", "Harness", "Dive into", "Unpack", "Straightforward".

## Product copy

Use concrete language that tells the user what happened or what to do. Preserve useful labels and status information. Styling, layout, and component choices are outside this skill's scope.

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
- Do not enforce a mechanical ban on punctuation or sentence structures, except one that the author's own style rules state.
- Prefer a focused edit over a wholesale rewrite.
- For a prose-only editing request, return the revised text unless commentary is requested. When this skill supports a larger task, preserve that task's required explanation, evidence, and delivery format.
- For a review, report findings without rewriting unless the user also asked for edits.
