# Juice CLI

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

## Images

Images are hosted by Juice until the generation is deleted, so the page can use their URLs as they are. To keep them in the project, run `juice get <id>`, download the URLs in `artifacts.assets`, and point the files at your copies. Deleting a generation removes its hosted images.

## Errors

- `402 INSUFFICIENT_FUNDS`: out of credits, nothing was created. The CLI prints the billing URL; tell the user.
- `429 TOO_MANY_REQUESTS`: 12 jobs already running. Wait for one to finish and retry.
- `REQUEST_NOT_ALLOWED`: the brief was refused; it needs a different brief.
- A failed generation prints its `error.message`; tell the user.
- `401` or `403`: check the API key.
