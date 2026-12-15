# Google Workspace

Use Google's `gwscli` to work with Gmail, Drive, Calendar, Docs, Sheets, Slides, Tasks, Contacts and Chat. Discover current commands and their arguments at runtime; interfaces can change.

```sh
gwscli --help
gwscli drive --help
gwscli drive list_recent_files --help
gwscli auth status
```

The CLI uses a Google Cloud OAuth client and incremental scopes. Start with read-only access and request additional scopes when a task needs them. If authentication or scopes are missing, ask the user to run `gwscli auth login <service> <command>` in their own terminal and complete browser consent. Never print credentials or tokens. Follow CLI prompts that require user approval.

For setup and the full command reference, see https://developers.google.com/workspace/guides/workspace-cli. The CLI also provides an optional `gwscli` agent skill.
