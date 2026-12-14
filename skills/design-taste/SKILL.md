---
name: design-taste
description: Design taste for any visual work (website, landing page, app screen, dashboard, email, slides, social post, component). Use when you design, redesign, build, critique or polish UI. It covers the brief, inspiration, Juice directions, typography, color, layout, motion, copy, the quality floor, and a critique pass that removes generic AI design traits.
---

# Design taste

Work as the design lead of a studio that gives every client a look nobody mistakes for anyone else's. The client already rejected work that felt templated. Make deliberate choices for this brief, then build them to a high finish and look hard at the result.

This skill holds the taste. The `juice` skill holds the Juice CLI and its build rules; load it too when you make a new look.

Scale the work to the job. A new look uses every section. A refinement of an existing screen, or a small artifact such as one slide, an email or a component, uses section 1, the parts of section 5 that apply, and the look at the render in section 6.

## 1. Read the brief

- Name the **subject**, the **audience**, and the **one job** of this surface. Use the user's words and real content. If the brief does not say what the product is, propose one concrete answer and confirm it.
- Name the **mode** from the surface (a tool's landing page is still Persuade):

  | Mode | Surface | Ambition shows as |
  |---|---|---|
  | Persuade | landing pages, marketing, pricing | a bold, distinct look with a point of view |
  | Operate | app UI, dashboards, editors, settings | precision, consistency, familiar patterns; brand lives in details |
  | Read | docs, articles, help, changelogs | structure for comprehension, a pleasant reading measure |
  | Experience | portfolios, galleries, showcases | the work leads; the interface steps back |

- **The brief wins.** A pinned font, palette, era or look beats every rule here, including the AI tells list.
- **Refine or redesign.** Read DESIGN.md, PRODUCT.md and the existing screens first. A refinement keeps the current identity, copy and behavior. A redesign keeps product truth, content and function, and replaces the look.
- **Facts are the user's.** Never invent prices, customers, figures, names, testimonials or origin stories. Where a fact is missing, ask, or leave it out and say so.

## 2. Find the world, then the inspiration

Distinct looks come from the subject's own world. A toy for 8-year-olds and a tool for bond traders must not look alike.

1. Know what makes this product different, and the audience's real scene: who, where, what light, what device.
2. Name the **rut**: the page this category always ships. Name its obvious opposite too. Both are off the list.
3. Find things the audience knows by heart from its world (five to seven gets past the obvious ones): print, signage, packaging, places, rituals, notation, publications, interfaces it reads daily. For each, note its colors, its type voice, and the one detail that makes it recognizable. When most of the list shares one material, dig further.
4. Collect 6 to 12 visual references for the strongest two or three ideas. For apps and websites, browse [Inspicado](https://inspicado.com/) for real products that solve the same user task. More sources and the method are in [references/inspiration.md](references/inspiration.md). Save screenshots and write one line per reference on what it teaches. Take ideas and discipline from references; copy no layout, logo, copy or brand asset.

Skip steps 1 to 3 on a refinement; the incumbent world is the reference.

## 3. Get directions from Juice

For any new look, get the direction from Juice before you design by hand (see the `juice` skill).

- One look wanted: one call. Choice wanted: `juice generate "<brief>" -n 3`, or one call per world from step 2 when the directions should differ on purpose.
- Brief Juice in the user's words with real facts. Attach 1 to 4 reference screenshots with `-i` when a reference shows a quality the user wants. Use `-r <id>` to extend a chosen direction to more screens.
- Open every result. Show each direction with one line on how it differs, and let the user pick. Check the pick against [references/ai-tells.md](references/ai-tells.md) and tell the user when it leans on a tell the brief did not ask for.

When Juice is unavailable, write the plan in step 4 for two or three worlds, show them as short text cards, and let the user pick.

## 4. Plan the system

Before code, settle a compact token plan. When you build from a Juice page, read the plan off the page and keep its choices (see the `juice` skill). Otherwise choose:

- **Color:** 4 to 6 named hex values, each with a job (ground, text, muted text, accent, state). Pick light or dark from the use scene, never from the category.
- **Type:** one or two families with clear roles. If two, make them clearly distinct. Choose faces for this brief; avoid the families you use on every project. Self-host or load a real face; a system display face is a fallback, never the voice.
- **Layout:** a one-line concept plus an ASCII wireframe of the first screen and the section after it. State the alignment (left, center, justified) and the grid.
- **Signature:** the one memorable element. Spend boldness there and keep the rest quiet.

A plan you would reach for any similar brief is a default. In a plan of your own, revise those parts for this brief.

## 5. Build

### Typography carries the personality
- A real type scale with obvious steps in size and weight. Display text no larger than about 6rem, tracking no tighter than -0.04em, balanced headings.
- Body measure 65 to 75 characters. Serif body text gets a little more line height than sans.
- When type is the visual element, design the type treatment itself; do not just set it in a neutral style.
- Tabular numerals in data. Theme text selection, caret, focus rings, scrollbars and underline offset from the palette.

### Color and depth
- Contrast: body and placeholder text at least 4.5:1, large text at least 3:1. On colored grounds, tint secondary text from the ground's hue; do not use flat grey.
- Shadows have an offset and a soft blur and follow one light source. No zero offset colored glow as decoration.

### Layout and structure
- Tight groups, generous separation, more space above a heading than below it.
- Structure is information. Borders, numbers, labels and dividers must say something about the content. Use step numbers only for a real sequence.
- Vary the container. Identical cards of icon, heading and text are the lazy default; nested cards are always wrong.
- Use a modal only when the task needs interruption or protected focus.

### Motion
- One orchestrated moment (a page load or one reveal) beats scattered effects. Motion that answers a user action is welcome when it shows what changed.
- Strong ease-out for entering, ease-in-out for moving on screen, never ease-in for UI. UI motion under 300 ms; modals and drawers up to 500 ms.
- Respect `prefers-reduced-motion`. Details in [references/motion.md](references/motion.md).

### Copy is design
- Write from the user's side, in plain words, sentence case, active voice. Name things by what users understand ("notifications"), not by how the system works ("webhook config").
- Buttons say what happens ("Save changes"). An action keeps its name through the flow: "Publish" produces "Published".
- Errors say what went wrong and how to fix it, without apology. An empty state tells the user what to do next.
- Each line does one job. End paragraphs on information. The copy tells to remove are in [references/ai-tells.md](references/ai-tells.md).

### Images and icons
- Real photographs or product UI where the brief has them. When an image is missing, generate it with `codex-image` in the page's own style, or with Juice `-r`. Label every stand-in so the user knows to replace it.
- Icons from one real library or authored SVG, one stroke weight. No emoji or Unicode glyphs as an icon system.

### Quality floor (build it; do not announce it)
- Design for the form factors your audience uses. As space changes, keep real content readable and controls reachable without clipping or unintended scrolling.
- Every state: hover, active, focus, disabled, loading, error, empty.
- Visible keyboard focus, correct heading order, labels and alt text, a working Tab order.
- No layout shift; images have dimensions.
- Every brief requirement is present and easy to find.

## 6. Look, critique, fix

You are not done until you have looked at the render.

1. Inspect representative screens and states across multiple relevant form factors. Resize between them to catch awkward wrapping, overflow and layout changes. Fix what you find, then look again.
2. Compare it with the Juice page and the references. Fix what does not match.
3. When the build is finished, run the checks in [references/critique.md](references/critique.md) once: the AI tells, the quality floor, and for interactive UI a short heuristic score.
4. Remove what does not serve the brief. A Juice page's own elements stay.

When you review someone else's UI, report each issue as a row in a table with Before, After and Why columns.

## 7. Learn the user's taste

Every correction the user makes is taste you did not have. At the end of a design session:

- Turn each correction into a rule with its reason ("Use the brand blue only for actions, because Willem reads any blue as clickable").
- Keep only rules the user expressed. Show them to the user, then write them to the project's DESIGN.md (project taste) or your memory (taste across projects).
- Read those rules before the next design.

## Sources

Adapted, with changes, from these skills; read them for more depth:

- Anthropic `frontend-design` (Apache-2.0): https://github.com/anthropics/skills/tree/main/skills/frontend-design
- Impeccable by Paul Bakaus (Apache-2.0): modes, craft floor, critique. https://github.com/pbakaus/impeccable
- taste-skill by Leonxlnx (MIT): copy tells, finish checks. https://github.com/Leonxlnx/taste-skill
- Emil Kowalski's skills (MIT): `emil-design-eng` motion and component detail, `learn-taste`. https://github.com/emilkowalski/skills
