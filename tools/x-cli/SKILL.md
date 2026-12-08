---
name: x-cli
description: Read X (Twitter) with the read-only x-cli: search recent posts, read posts and replies, look up users and timelines.
---

# X (Twitter)

Use `x-cli` to read X: search recent posts, read a post or its replies, and look up users and their timelines. It is read-only and uses the Newsly app token. Each read costs X API credit, so keep `--max` small.

```sh
x-cli search "from:simonw datasette -is:retweet" --max 20   # last 7 days; X query operators work
x-cli tweet <id-or-url>
x-cli thread <id-or-url>        # the post and replies from the last 7 days
x-cli user <username>
x-cli timeline <username> --max 20
```

Add `--json` for structured output.
