# Motion and interaction detail

Most of these details are never noticed one by one. Together they make an interface feel right.

## Should it animate?

| How often the user sees it | Decision |
|---|---|
| 100+ times a day (keyboard shortcuts, command palette) | No animation |
| Tens of times a day (hover, list navigation) | Remove or reduce a lot |
| Sometimes (modals, drawers, toasts) | Standard animation |
| Rarely (onboarding, first success, celebration) | Delight is allowed |

Never animate keyboard actions. Every animation needs a purpose: spatial consistency (a toast leaves the way it came), state change, explanation, feedback on press, or avoiding a jarring jump. "It looks cool" on a frequent action is no purpose.

## Easing and duration

- Entering or leaving: ease-out. Moving on screen: ease-in-out. Color or hover: ease. Constant motion: linear. Never ease-in for UI; it delays the moment the user watches.
- The built-in curves are weak. Use stronger ones:

  ```css
  --ease-out: cubic-bezier(0.23, 1, 0.32, 1);
  --ease-in-out: cubic-bezier(0.77, 0, 0.175, 1);
  --ease-drawer: cubic-bezier(0.32, 0.72, 0, 1);
  ```

| Element | Duration |
|---|---|
| Button press | 100–160 ms |
| Tooltip, small popover | 125–200 ms |
| Dropdown, select | 150–250 ms |
| Modal, drawer | 200–500 ms |

Keep UI motion under 300 ms except modals, drawers and toasts. Faster motion makes the app feel faster.

## Component rules

- Pressable elements scale to 0.95–0.98 on `:active` (`transition: transform 160ms var(--ease-out)`).
- Never animate from `scale(0)`. Start from `scale(0.95)` with `opacity: 0`.
- Popovers scale from their trigger (`transform-origin` at the trigger). Modals stay centered.
- Tooltips: delay the first one; open the next ones at once, without animation.
- Use CSS transitions for UI that can be retriggered; keyframes restart from zero.
- `@starting-style` animates entry without JavaScript.
- When a crossfade looks like two objects, add `filter: blur(2px)` during the change. Keep blur under 20 px.
- Name the properties you transition. Never `transition: all`.
- Animate `transform`, `opacity`, `filter`, `clip-path`; avoid animating layout properties.
- Springs (`{ type: "spring", duration: 0.5, bounce: 0.2 }`) for drag, gestures and interruptible motion. Keep bounce at 0.1–0.3 and only where play fits.

## Page motion

- One authored moment per page: a load sequence or one reveal. Skip the same entrance on every section.
- Animate from a visible default so the page works without JavaScript and in screenshots.
- For an authored animation, step through the rendered frames between keyframes and check continuity: no drift, clipping, warping or jumps, and contact points stay put (a planted foot does not slide until the next step).
- `prefers-reduced-motion: reduce` removes movement and keeps opacity changes short.
