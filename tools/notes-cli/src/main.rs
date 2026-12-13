//! Read, search and edit Apple Notes through the Notes scripting dictionary (JXA over osascript).

use clap::{Args as ClapArgs, Parser, Subcommand};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command as Process, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
use wa_tool::{fail, one_line, print_json};

const SCRIPT: &str = include_str!("notes.js");
const SNIPPET_CHARS: usize = 160;

/// Read, search and edit Apple Notes. NOTE is a note id, its short id (p1234) or its exact title.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Print JSON instead of text.
    #[arg(short, long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List folders.
    Folders,
    /// List notes, newest change first.
    List {
        /// Folder name or id.
        #[arg(short, long)]
        folder: Option<String>,
        #[arg(short, long, default_value_t = 50)]
        max: usize,
    },
    /// Find notes that contain every word of QUERY, in the title or the text.
    Search {
        query: String,
        #[arg(short, long)]
        folder: Option<String>,
        /// Match titles only.
        #[arg(long)]
        title: bool,
        #[arg(short, long, default_value_t = 20)]
        max: usize,
    },
    /// Show one note as text, or as the HTML that Notes stores.
    Show {
        note: String,
        #[arg(long)]
        html: bool,
    },
    /// Create a note. The title becomes its first line.
    Create {
        #[arg(short, long)]
        folder: String,
        #[arg(short, long)]
        title: String,
        #[command(flatten)]
        body: Body,
    },
    /// Replace a note's whole body. The first line of the new body is its title.
    Edit {
        note: String,
        #[command(flatten)]
        body: Body,
        /// Write even if the note has attachments, which the rewrite can remove.
        #[arg(long)]
        force: bool,
    },
    /// Add text or HTML to the end of a note.
    Append {
        note: String,
        #[command(flatten)]
        body: Body,
        #[arg(long)]
        force: bool,
    },
    /// Replace a note's title (its first line).
    Title {
        note: String,
        title: String,
        #[arg(long)]
        force: bool,
    },
    /// Move a note to another folder.
    Move {
        note: String,
        #[arg(short, long)]
        folder: String,
    },
    /// Delete a note. Notes keeps it in Recently Deleted for 30 days.
    Delete { note: String },
}

/// New body content from a file, or `-` for stdin.
#[derive(ClapArgs)]
#[group(required = false, multiple = false)]
struct Body {
    /// HTML file: <div> per line, <h1>/<h2>/<h3>, <b>, <i>, <ul><li>, <a href>.
    #[arg(long, value_name = "FILE")]
    html: Option<PathBuf>,
    /// Plain text file; each line becomes one line in the note.
    #[arg(long, value_name = "FILE")]
    text: Option<PathBuf>,
}

impl Body {
    fn read(&self) -> Option<String> {
        match (&self.html, &self.text) {
            (Some(path), _) => Some(read_input(path)),
            (_, Some(path)) => Some(text_to_html(&read_input(path))),
            _ => None,
        }
    }

    fn required(&self) -> String {
        self.read()
            .unwrap_or_else(|| fail("Pass --html FILE or --text FILE (use - for stdin)."))
    }
}

fn read_input(path: &PathBuf) -> String {
    if path.as_os_str() == "-" {
        let mut input = String::new();
        std::io::stdin()
            .read_to_string(&mut input)
            .unwrap_or_else(|error| fail(format!("Cannot read stdin: {error}")));
        return input;
    }
    std::fs::read_to_string(path)
        .unwrap_or_else(|error| fail(format!("Cannot read {}: {error}", path.display())))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn strip_tags(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .trim()
        .to_string()
}

fn text_to_html(text: &str) -> String {
    text.lines()
        .map(|line| match line.trim() {
            "" => "<div><br></div>".to_string(),
            _ => format!("<div>{}</div>", escape(line)),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Send one request to the JXA script on stdin (note HTML can exceed the argument limit)
/// and return its JSON reply.
fn notes(request: Value) -> Value {
    let mut child = Process::new("osascript")
        .args(["-l", "JavaScript", "-e", SCRIPT])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| fail(format!("Cannot run osascript: {error}")));
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(request.to_string().as_bytes())
            .unwrap_or_else(|error| fail(format!("Cannot send the request to osascript: {error}")));
    }
    let output = child
        .wait_with_output()
        .unwrap_or_else(|error| fail(format!("osascript failed: {error}")));
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        fail(format!("Notes: {}", message.trim()));
    }
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| fail(format!("Notes returned invalid JSON: {error}")))
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("")
}

/// `x-coredata://…/ICNote/p1234` → `p1234`.
fn short_id(id: &str) -> &str {
    id.rsplit('/').next().unwrap_or(id)
}

fn folder_id(name_or_id: &str) -> String {
    let folders = notes(json!({ "op": "folders" }));
    let matches: Vec<&Value> = folders
        .as_array()
        .into_iter()
        .flatten()
        .filter(|folder| {
            text(folder, "id") == name_or_id
                || text(folder, "name").eq_ignore_ascii_case(name_or_id)
        })
        .collect();
    match matches.as_slice() {
        [folder] => text(folder, "id").to_string(),
        [] => fail(format!(
            "No folder named {name_or_id}. Run `notes-cli folders`."
        )),
        _ => fail(format!(
            "Several folders are named {name_or_id}; pass one of these ids: {}",
            matches
                .iter()
                .map(|f| text(f, "id"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// All notes (optionally with their text), limited to one folder when given.
/// Without a folder, notes in Recently Deleted are left out.
fn all_notes(folder: Option<&str>, with_text: bool) -> Vec<Value> {
    let folder = folder.map(folder_id);
    let mut list: Vec<Value> = match notes(json!({ "op": "notes", "text": with_text })) {
        Value::Array(list) => list,
        _ => fail("Notes returned an unexpected note list."),
    };
    match folder {
        Some(folder) => list.retain(|note| text(note, "folder_id") == folder),
        None => list.retain(|note| text(note, "folder") != "Recently Deleted"),
    }
    list.sort_by(|a, b| text(b, "modified").cmp(text(a, "modified")));
    list
}

/// Resolve a full id, a short id, or an exact (case-insensitive) title to a full note id.
fn note_id(note: &str) -> String {
    if note.starts_with("x-coredata://") {
        return note.to_string();
    }
    let list = all_notes(None, false);
    let matches: Vec<&Value> = list
        .iter()
        .filter(|n| short_id(text(n, "id")) == note || text(n, "name").eq_ignore_ascii_case(note))
        .collect();
    match matches.as_slice() {
        [found] => text(found, "id").to_string(),
        [] => fail(format!(
            "No note with id or title {note}. Try `notes-cli search`."
        )),
        _ => {
            eprintln!("Several notes match {note}; pass one of these ids:");
            for found in matches {
                eprintln!(
                    "{}  {}  {}",
                    text(found, "id"),
                    text(found, "modified").get(..10).unwrap_or(""),
                    text(found, "folder")
                );
            }
            std::process::exit(1)
        }
    }
}

/// Read a note and refuse changes Notes cannot make safely.
fn writable(id: &str, force: bool) -> Value {
    let note = notes(json!({ "op": "get", "id": id }));
    if note["locked"].as_bool() == Some(true) {
        fail("The note is locked. Unlock it in Notes first.");
    }
    let attachments = note["attachments"].as_u64().unwrap_or(0);
    if attachments > 0 && !force {
        fail(format!(
            "The note has {attachments} attachment(s) that a body rewrite can remove. Pass --force to write anyway."
        ));
    }
    note
}

/// Save a note's current HTML before a change, so any edit can be undone with `edit --html`.
fn backup(note: &Value) {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let path = wa_tool::home()
        .join(".local/state/notes-cli/backups")
        .join(format!("{nanos}-{}.html", short_id(text(note, "id"))));
    wa_tool::write_file(&path, text(note, "html").as_bytes());
    eprintln!("Backup: {}", path.display());
}

/// Check the note, back it up, then write the body that `change` builds from the current HTML.
fn rewrite(note: &str, force: bool, change: impl FnOnce(&Value) -> String) -> Value {
    let id = note_id(note);
    let current = writable(&id, force);
    let html = change(&current);
    backup(&current);
    notes(json!({ "op": "set", "id": id, "html": html }))
}

/// Replace the title line. Notes uses the first line with text as the title, so the change
/// is only safe when the first HTML line holds exactly that title.
fn retitle(note: &Value, title: &str) -> String {
    let html = text(note, "html");
    let (first, rest) = html.split_once('\n').unwrap_or((html, ""));
    if strip_tags(first) != text(note, "name") {
        fail(
            "The first line of this note is not its title (blank line, list or image). Use `show --html` and `edit --html`.",
        );
    }
    format!("<h1>{}</h1>\n{rest}", escape(title))
}

fn print_note_line(note: &Value) {
    println!(
        "{:<8} {}  {:<16} {}",
        short_id(text(note, "id")),
        text(note, "modified").get(..10).unwrap_or(""),
        one_line(text(note, "folder"), 16),
        one_line(text(note, "name"), 90)
    );
}

fn print_notes(list: &[Value]) {
    for note in list {
        print_note_line(note);
        if let Some(snippet) = note["snippet"].as_str() {
            println!("         {snippet}");
        }
    }
}

fn print_note(note: &Value, html: bool) {
    println!("{}", text(note, "name"));
    println!(
        "id {}  folder {}  created {}  modified {}  attachments {}",
        short_id(text(note, "id")),
        text(note, "folder"),
        text(note, "created"),
        text(note, "modified"),
        note["attachments"]
    );
    println!();
    match (note["locked"].as_bool(), html) {
        (Some(true), _) => println!("(locked)"),
        (_, true) => println!("{}", text(note, "html")),
        (_, false) => println!("{}", text(note, "text")),
    }
}

/// Text around the first query word, on one line.
fn snippet(body: &str, words: &[String]) -> String {
    let lower = body.to_lowercase();
    let start = words
        .iter()
        .filter_map(|word| lower.find(word.as_str()))
        .min()
        .map(|byte| lower[..byte].chars().count())
        .unwrap_or(0);
    let from = start.saturating_sub(SNIPPET_CHARS / 3);
    let window: String = body.chars().skip(from).take(SNIPPET_CHARS).collect();
    one_line(&window, SNIPPET_CHARS)
}

fn search(query: &str, folder: Option<&str>, titles_only: bool, max: usize) -> Vec<Value> {
    let words: Vec<String> = query
        .to_lowercase()
        .split_whitespace()
        .map(String::from)
        .collect();
    if words.is_empty() {
        fail("The search query is empty.");
    }
    let mut hits: Vec<(usize, Value)> = all_notes(folder, !titles_only)
        .into_iter()
        .filter_map(|mut note| {
            let title = text(&note, "name").to_lowercase();
            let body = text(&note, "text").to_lowercase();
            let all_found = words.iter().all(|w| title.contains(w) || body.contains(w));
            if !all_found {
                return None;
            }
            let title_hits = words.iter().filter(|w| title.contains(w.as_str())).count();
            if !titles_only {
                note["snippet"] = json!(snippet(text(&note, "text"), &words));
            }
            if let Some(fields) = note.as_object_mut() {
                fields.remove("text");
            }
            Some((title_hits, note))
        })
        .collect();
    // Stable sort keeps newest first among notes with the same number of title matches.
    hits.sort_by_key(|hit| std::cmp::Reverse(hit.0));
    hits.into_iter().take(max).map(|(_, note)| note).collect()
}

fn main() {
    let args = Args::parse();
    let json = args.json;
    let show_note = |note: Value| match json {
        true => print_json(&note),
        false => print_note_line(&note),
    };
    match args.command {
        Command::Folders => {
            let folders = notes(json!({ "op": "folders" }));
            if json {
                return print_json(&folders);
            }
            for folder in folders.as_array().into_iter().flatten() {
                println!("{:<40} {}", text(folder, "name"), text(folder, "account"));
            }
        }
        Command::List { folder, max } => {
            let list: Vec<Value> = all_notes(folder.as_deref(), false)
                .into_iter()
                .take(max)
                .collect();
            match json {
                true => print_json(&Value::Array(list)),
                false => print_notes(&list),
            }
        }
        Command::Search {
            query,
            folder,
            title,
            max,
        } => {
            let hits = search(&query, folder.as_deref(), title, max);
            match json {
                true => print_json(&Value::Array(hits)),
                false => print_notes(&hits),
            }
        }
        Command::Show { note, html } => {
            let found = notes(json!({ "op": "get", "id": note_id(&note) }));
            match json {
                true => print_json(&found),
                false => print_note(&found, html),
            }
        }
        Command::Create {
            folder,
            title,
            body,
        } => {
            let content = body.read().unwrap_or_default();
            let html = format!("<h1>{}</h1>\n{content}", escape(&title));
            show_note(notes(
                json!({ "op": "create", "folder": folder_id(&folder), "html": html }),
            ));
        }
        Command::Edit { note, body, force } => {
            let html = body.required();
            show_note(rewrite(&note, force, |_| html));
        }
        Command::Append { note, body, force } => {
            let extra = body.required();
            show_note(rewrite(&note, force, |current| {
                format!("{}\n{extra}", text(current, "html"))
            }));
        }
        Command::Title { note, title, force } => {
            show_note(rewrite(&note, force, |current| retitle(current, &title)));
        }
        Command::Move { note, folder } => {
            let moved =
                notes(json!({ "op": "move", "id": note_id(&note), "folder": folder_id(&folder) }));
            match json {
                true => print_json(&moved),
                false => println!("Moved {}", text(&moved, "moved")),
            }
        }
        Command::Delete { note } => {
            let id = note_id(&note);
            backup(&writable(&id, true));
            let deleted = notes(json!({ "op": "delete", "id": id }));
            match json {
                true => print_json(&deleted),
                false => println!("Deleted {}", text(&deleted, "deleted")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_becomes_escaped_note_lines() {
        assert_eq!(
            text_to_html("a < b\n\nc"),
            "<div>a &lt; b</div>\n<div><br></div>\n<div>c</div>"
        );
    }

    #[test]
    fn snippet_starts_near_the_first_match() {
        let body = format!("{} needle here", "x ".repeat(200));
        assert!(snippet(&body, &["needle".to_string()]).contains("needle here"));
    }
}
