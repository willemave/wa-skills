# Critique

Review the finished render across the form factors chosen for the brief. Pay particular attention to where the layout reflows. Fix everything one look shows before you look again.

## 1. AI tells

Go through [ai-tells.md](ai-tells.md). For each tell you find that the brief did not ask for, rewrite the element.

## 2. Quality floor

- [ ] Contrast: body and placeholder text ≥ 4.5:1, large text ≥ 3:1.
- [ ] Type: body measure 65–75 characters; obvious steps in size and weight; no overflow at any width with the real copy.
- [ ] Spacing: tight groups, clear separation, more space above headings than below.
- [ ] States: hover, active, focus, disabled, loading, error, empty all designed.
- [ ] Keyboard: visible focus, logical Tab order, no trap.
- [ ] Semantics: one `h1`, ordered headings, labels on inputs, alt text on images, `lang` set.
- [ ] Browser surfaces themed: selection, caret, focus ring, scrollbar, link underline.
- [ ] Motion: one authored moment; reduced motion respected.
- [ ] Performance: no layout shift; images sized; no heavy effect on scroll.
- [ ] Coverage: every brief requirement present and findable in seconds.
- [ ] Facts: no invented prices, figures, names or quotes.

## 3. Heuristic score (interactive UI)

For an app screen or flow, score 0 to 4 for each. Anything under 3 gets a fix. Skip this section for a static page, slide or email.

| Heuristic | 4 means |
|---|---|
| System status | Every action confirms; progress is always visible |
| Real world match | It speaks the user's language throughout |
| User control | Undo, cancel, back and escape work everywhere |
| Consistency | Similar things look and behave the same |
| Error prevention | Risky actions are guarded; inputs constrain bad values |
| Recognition over recall | Options and context are visible; no memory bridges |
| Efficiency | Frequent tasks are fast; shortcuts for experts |
| Minimal design | Nothing competes with the main job |
| Error recovery | Errors name the problem and the fix |
| Help | Help is in context where it is needed |

Also check cognitive load: no wall of options, no hidden navigation, no jargon, one task per screen.

## 4. Taste

- Is there one memorable element, with the rest quiet?
- Would this look the same for any other product in the category? If yes, push the world from the brief further.
- Remove what does not serve the brief. A Juice page's own elements stay.

## Report format

When you review UI, give one table:

| Before | After | Why |
|---|---|---|
| `transition: all 300ms` | `transition: transform 200ms var(--ease-out)` | Name the properties; `all` animates layout |
| Eyebrow "FEATURES" over every heading | Heading alone | Template chrome; the heading carries itself |
