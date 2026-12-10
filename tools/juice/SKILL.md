---
name: juice
description: Juice is a taste model. Use it whenever you are asked to design or redesign anything visual (a website, an app screen or a whole flow, a dashboard, an email, a slide deck, a social post, a document), before you design anything yourself. The `juice` CLI answers a brief with one finished, designed HTML page with its own hosted images. That page is the design direction; build from it and do not restyle it.
---

# Juice

Juice is a taste model. You send a brief; it returns one finished HTML page (layout, type, color, copy and images) that is one **design direction**. Your part is the brief, the build and the user's requests. Do not design by yourself what you can get from Juice, and do not "improve" what it gives you.

Adapted from Juice's own skill (https://tryjuice.ai/platform/skills/juice/SKILL.md). It uses the local `juice` CLI with an API key, so it needs no MCP server or OAuth. Full API docs: https://tryjuice.ai/llms.txt.

## The CLI

`juice` is a Rust CLI built from wa-skills and linked at `~/.local/bin/juice`. It reads the key from `JUICE_API_KEY` or `JUICE_AI`, in the environment or `~/.env`.

```sh
# Make a page, wait for it (about 1 to 3 minutes), save it. Prints {"id", "title", "file"}.
juice generate "A landing page for a family bakery in Lisbon, warm and editorial." -o page.html

# Several directions from one brief: saves page-1.html, page-2.html, page-3.html
juice generate "..." -n 3 -o page.html

# Give it a logo, product photo or screenshot (https URL, data URL or local file; up to 4)
juice generate "A pricing page for Acme. The attached image is the logo." -i ./logo.png

# Build on finished generations, like the previous screen of a flow (up to 5)
juice generate "The checkout screen for the same store." -r gen_abc123

# Start without waiting, then save later (also resumes after a timeout)
juice generate "..." --no-wait
juice save gen_abc123 -o page.html

juice share gen_abc123     # public link to send before it is built
juice get gen_abc123       # full JSON, including artifacts metadata
juice list | me | cancel <id> | delete <id>
```

Run `juice generate` in the background when your harness supports it, since it blocks for minutes. It polls every 5 seconds and gives up after 15 minutes with a `juice save <id>` hint.

## Decide how to call it

| The user wants | Calls | What you do with the result |
|---|---|---|
| One page or screen | 1 | Build it exactly as Juice made it. |
| Several screens or pages in one look (an app flow, a site, a deck) | 1, for the screen that carries the most design | Use that page as it is, then build every other screen yourself from its system. |
| Something that is not a web page (email, slides, social post, PDF, native UI) | 1 | Make the deliverable in its own format, carrying the design across. |
| Different directions to choose from | 1 call with `-n` (up to 4), or one call per brief when the directions should differ on purpose | Open each file, show them to the user with one line on how each differs, let the user pick, then build from the pick. |
| A new look for something that exists | 1 new call | Build the new look from the Juice page. |

One direction is one call. More screens in the same look do not need more calls; more looks do.

## Write the brief

Keep it close to what the user asked. Juice makes good pages from simple prompts. Pass on the user's request in their own words with only the details they gave: real content (names, products, prices, dates) and any look they asked for. Do not add a style, palette, mood, sections or photo directions they did not ask for. Write a longer brief only when the user asks for more detail or gives it. For a flow, brief the screen that carries the most design, and include the facts for the whole product (prices, tiers, names) so Juice does not invent different ones.

## The design is Juice's

Treat the page like a file from the user's designer.

- **Use a requested page 1:1.** Do not restyle, tidy, refactor or change fonts, colors, spacing, sizes, copy, images, sections or effects.
- **Change only what the user asks for.**
- **Porting into a framework** (React, Next.js, Vue, Svelte, a CMS): keep the same structure, CSS values, fonts, copy and images. Side by side it must look identical. If a part cannot be ported exactly, keep its original HTML and CSS.
- **Make it work without changing how it looks.** Wire links, forms, navigation and data.
- **The facts are the user's.** Replace a price, name, date or claim the user did not give, or that contradicts them, with the user's fact and change nothing around it. Where the user gave no fact, ask or leave it out and say so. An image of the wrong subject is a wrong fact: tell the user, and replace it only with their picture or a new generation.

## Extending one direction to more screens

Read the page's CSS first and write down its system: font families and weights, type sizes and steps, each color and its job, spacing rhythm, radii, borders, shadows, image cropping and treatment, copy tone, and the main idea of the composition.

- Build every further screen only from that system. A new element (table, form, empty state, modal) takes its type, color, spacing and shape from the nearest thing on the Juice page. Add no new font, color, radius, shadow, gradient, icon style or decoration.
- Reuse its components as they are and keep its density and restraint.
- If a screen needs an image you do not have, generate that screen with `-r <first id>`.
- Call again with `-r` only when a screen needs design decisions the first page cannot answer. Two or three anchors are enough for a product. If a later anchor uses other fonts or colors, the first page wins.
- **Look before you report.** Screenshot every screen you built next to the Juice page, top to bottom, and fix what does not match.

## Carrying it into another medium

Brief Juice for the deliverable in plain words, then make the real thing in its own format.

- **Keep:** type, palette and color roles, proportions and empty space, shapes, images and their treatment, words and tone, the main idea of the composition.
- **Adapt:** size and aspect, amount of content per page or slide, and the format's rules (email-safe markup, slide masters, native components).
- A deck or multi-page document is several screens in one look. Check every slide or page at its real size before you report.

## Images

Images are hosted by Juice until the generation is deleted, so the page can use their URLs as they are. To keep them in the project, run `juice get <id>`, download the URLs in `artifacts.assets`, and point the files at your copies. Deleting a generation removes its hosted images.

## Errors

- `402 INSUFFICIENT_FUNDS`: out of credits, nothing was created. The CLI prints the billing URL; tell the user.
- `429 TOO_MANY_REQUESTS`: 12 jobs already running. Wait for one to finish and retry.
- `REQUEST_NOT_ALLOWED`: the brief was refused; it needs a different brief.
- A failed generation prints its `error.message`; tell the user.
- `401` or `403`: the key is missing or wrong. Tell the user. Then use the fallback in `design-taste` (text directions for the user to pick), unless the user asked for Juice by name.

## When you are done

Report the design as the work itself: what you built and where, the changes asked for, and anything left open (facts you did not have, links not wired). Do not explain how the design was obtained, and fix broken markup or CSS without listing each fix.
