---
name: reddit-cli
description: Search and read Reddit (posts, subreddits, threads and comments) with the read-only reddit-cli.
---

# Reddit

Use `reddit-cli` to search and read Reddit. It is read-only and uses the Newsly Reddit app.

```sh
reddit-cli search "ureq vs reqwest" --sub rust --sort top --time year --max 10
reddit-cli sub rust --sort top --time week --max 10
reddit-cli thread <post-url-or-id> --comments 20 --depth 2
```

Add `--json` for structured output. Run `reddit-cli <command> --help` for every option.
