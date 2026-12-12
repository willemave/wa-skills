# Apple Notes

Use `notes-cli` to list, search, read and edit the user's Apple Notes on this Mac. Load the `notes-cli` skill before you change a note.

```sh
notes-cli search "harness stack" --folder "Voice Notes"
notes-cli show p3805                     # NOTE is a short id, full id or exact title
notes-cli edit p3805 --html new.html     # replaces the body; the old HTML is backed up first
```

Add `--json` for structured output. Run `notes-cli <command> --help` for every option.
