# Browser

Use the `surf` CLI for tasks in the user's logged-in Chrome: reading or acting on a page, filling forms, screenshots, and site data that needs a login. Load the `surf` skill before the first use; run `surf <command> --help` for flags.

```sh
export SURF_SESSION="<project>-<agent>"
surf session.ensure "$SURF_SESSION" about:blank
surf go "https://example.com" && surf wait.ready && surf page.read
```

Act on refs from `page.read` (`surf click e5`). Close your session with `surf session.close "$SURF_SESSION"` when done. Use Cua Driver only for native apps or when surf cannot reach a page.
