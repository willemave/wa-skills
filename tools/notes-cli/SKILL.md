---
name: notes-cli
description: Read, search and edit Apple Notes on this Mac with the notes-cli Rust CLI. Use when the user asks to find, read, create, rewrite, retitle, move or delete notes in Apple Notes.
---

# notes-cli

`notes-cli` drives Notes.app through its scripting dictionary (JXA over `osascript`). Notes has no public framework, and its database (`NoteStore.sqlite`) is read-only gzip protobuf behind Full Disk Access, so Apple Events are the supported way to write. The first run asks the user to let the terminal control Notes (System Settings › Privacy & Security › Automation).

## Find and read

```sh
notes-cli folders
notes-cli list --folder "Voice Notes" --max 20      # newest change first
notes-cli search "seller sim evals"                 # every word must match, title or text
notes-cli search "career" --title                   # titles only
notes-cli show p3706                                # plain text
notes-cli show p3706 --html                         # the HTML Notes stores
```

- NOTE is a short id (`p3706`), a full id (`x-coredata://…/ICNote/p3706`) or an exact title. An ambiguous title fails and lists the ids.
- A folder is a name or a folder id. Two folders can share a name (there are two `Square` folders); the error lists their ids.
- `list` and `search` leave out Recently Deleted unless you pass `--folder "Recently Deleted"`.
- One search reads every note, about 3–4 seconds for 2,000 notes. Use `--json` and filter locally when you need several passes.

## Change notes

```sh
notes-cli create --folder Notes --title "Trip plan" --text plan.txt
notes-cli edit p3706 --html clean.html              # replace the whole body
notes-cli append p3706 --text - <<< "Follow-up: call Dana"
notes-cli title p3706 "2026-08-19 · Seller Sim and Evals"
notes-cli move p3706 --folder zzArchive
notes-cli delete p3706                              # goes to Recently Deleted for 30 days
```

- The title is the first line of the body. `title` replaces that line with an `<h1>`, and refuses when the first HTML line is not the title (a blank line, list or image comes first); use `show --html` and `edit --html` then. `edit` takes the title from the first line of the new body.
- `--text FILE` turns each line into a note line. `--html FILE` takes Notes HTML. Use `-` for stdin.
- Notes HTML: one block element per line. `<h1>` is Title, `<h2>` Heading, `<h3>` Subheading, `<div>` body text, `<div><br></div>` a blank line, `<ul><li>` and `<ol><li>` lists, `<b>`, `<i>`, `<a href>`. Notes rewrites these into its own styled markup when it saves.
- Before `edit`, `append`, `title` and `delete`, the CLI saves the old HTML to `~/.local/state/notes-cli/backups/<unix-nanoseconds>-<short-id>.html` and prints the path. Undo with `notes-cli edit NOTE --html <backup>`.
- Rewrites refuse notes with attachments (images, scans, drawings), because a body rewrite can remove them. Pass `--force` only after the user agrees. Locked notes cannot be read, changed or deleted until the user unlocks them.
- A rewrite sends the HTML back through Apple Events. Checklist ticks are not in that HTML, so `edit`, `append` and `title` can turn a checklist into a plain list. Ask before you rewrite a note with a checklist.

## Cleaning up notes

1. `show --json` the notes and keep the originals.
2. Build the new HTML in a script. Check that every original sentence is still in the new text before you write.
3. Change one note, `show --html` it, then do the rest.
4. Report what changed and where the backups are.
