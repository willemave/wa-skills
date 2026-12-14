# Finding inspiration

Collect references for the two or three strongest ideas from the subject's world, before you brief Juice. Look at the subject's own world first, then at the best work in the category.

## Sources

| Need | Where |
|---|---|
| Real app screens and flows | [Inspicado](https://inspicado.com/), Mobbin (needs login; MCP `mobbin` in Claude Code), Refero |
| Landing pages and sites | [Inspicado](https://inspicado.com/), Recent (formerly Godly), Awwwards, One Page Love, SiteInspire, Land-book, Minimal Gallery, Lapa Ninja |
| Moodboards, print, objects | Savee, Are.na, Cosmos |
| Type in use | Typewolf, Fonts In Use |
| Motion and interaction | Devouring Details, Rauno Freiberg and Emil Kowalski's sites |
| The subject's own world | museum archives, packaging, signage, manuals, magazines and maps from the field |

SiteInspire and One Page Love offer free MCP servers. Mobbin and Refero are paid.

On Inspicado, use **Screens** for hierarchy, **Flows** for the sequence of decisions, **UI Elements** for individual controls and **Sites** for page structure. For example, when designing checkout, follow a flow to see when shipping costs appear and how the total changes.

## Method

1. Search with `exa-search` for the subject's world and the category, for example `exa-search "1970s Swiss railway timetable design"` or `exa-search "best developer tool landing page 2026" --max-results 10`.
2. Open public galleries with `agent-browser` and screenshot the parts that matter (or use `cua-driver` when a site needs the user's logged-in Chrome):

   ```sh
   agent-browser --session "design-<task>" open "https://www.siteinspire.com/websites?categories=..."
   agent-browser --session "design-<task>" wait --load networkidle
   agent-browser --session "design-<task>" screenshot --full "$PWD/refs/01-siteinspire.png"
   ```

3. Use `x-cli search "<topic> design" --max 20` and `reddit-cli search "<topic>" --sub web_design` to see what designers and users point to.
4. Save each reference in the task folder as `refs/NN-<source>.png`. Write `refs/NOTES.md` with one line per reference: what it teaches (type pairing, grid, color roles, image treatment, motion, density).
5. Pick 1 to 4 references that show the quality you want and pass them to Juice with `-i`.

Take ideas and discipline from a reference: a palette's commitment, a grid's density, a type scale. Copy no layout whole, and no logo, copy, illustration or brand asset.
