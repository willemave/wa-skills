//! Generate raster images with the Codex CLI's built-in image tool. It runs `codex exec`, so
//! images use the ChatGPT subscription; API keys are removed from its environment.

use clap::{Parser, ValueEnum};
use serde_json::{Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const RUN_LIMIT: Duration = Duration::from_secs(15 * 60);
const POLL_INTERVAL: Duration = Duration::from_millis(500);
const ERROR_TAIL_CHARS: usize = 800;
/// Variables that make Codex bill API tokens instead of the subscription.
const API_KEY_VARIABLES: [&str; 2] = ["OPENAI_API_KEY", "CODEX_API_KEY"];

/// Generate PNG images with Codex on the ChatGPT subscription.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// What to draw: subject, style, medium, lighting, background.
    prompt: String,
    /// Output file. With --count, files are named image-1.png, image-2.png, ...
    #[arg(short, long, default_value = "image.png")]
    output: PathBuf,
    /// Number of images, 1 to 4. Each one uses subscription quota.
    #[arg(short = 'n', long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=4))]
    count: u8,
    #[arg(short, long, value_enum, default_value_t = Aspect::Square)]
    aspect: Aspect,
    /// Reference image to edit or match (png, jpg, webp). Repeatable.
    #[arg(short, long)]
    image: Vec<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Aspect {
    /// 1024x1024
    Square,
    /// 1024x1536
    Portrait,
    /// 1536x1024
    Landscape,
}

impl Aspect {
    fn describe(self) -> &'static str {
        match self {
            Aspect::Square => "square (1024x1024)",
            Aspect::Portrait => "portrait (1024x1536)",
            Aspect::Landscape => "landscape (1536x1024)",
        }
    }
}

fn main() {
    let args = Args::parse();
    // Codex runs in a temp folder, so pass references as absolute paths.
    let references: Vec<PathBuf> = args
        .image
        .iter()
        .map(|image| {
            image
                .canonicalize()
                .unwrap_or_else(|error| wa_tool::fail(format!("{}: {error}", image.display())))
        })
        .collect();
    require_subscription_login();

    let workdir = std::env::temp_dir().join(format!("codex-image-{}", std::process::id()));
    std::fs::create_dir_all(&workdir).unwrap_or_else(|error| {
        wa_tool::fail(format!("Cannot create {}: {error}", workdir.display()))
    });
    eprintln!(
        "Generating {} image(s) with Codex. This takes about 1 minute per image.",
        args.count
    );
    let run = run_codex(&prompt(&args), &references, &workdir);
    let _ = std::fs::remove_dir_all(&workdir);

    let images = match &run.thread_id {
        Some(thread_id) => generated_images(thread_id),
        None => vec![],
    };
    if images.is_empty() {
        wa_tool::fail(format!(
            "Codex made no image ({}). Thread: {}. Last message: {}\n{}",
            run.outcome,
            run.thread_id.as_deref().unwrap_or("none"),
            run.last_message,
            run.errors
        ));
    }
    if run.outcome != "finished" || images.len() != args.count as usize {
        eprintln!(
            "Asked for {} image(s); Codex made {} ({}). {}",
            args.count,
            images.len(),
            run.outcome,
            run.errors
        );
    }

    let mut files = vec![];
    for (index, image) in images.iter().enumerate() {
        let path = wa_tool::numbered_path(&args.output, index + 1, args.count as usize);
        let bytes = std::fs::read(image).unwrap_or_else(|error| {
            wa_tool::fail(format!("Cannot read {}: {error}", image.display()))
        });
        wa_tool::write_file(&path, &bytes);
        files.push(path.display().to_string());
    }
    println!("{}", json!({ "thread_id": run.thread_id, "files": files }));
}

/// Exit unless Codex is logged in with ChatGPT, so no run is billed to an API key.
fn require_subscription_login() {
    let mut command = Command::new("codex");
    command.args(["login", "status"]);
    for variable in API_KEY_VARIABLES {
        command.env_remove(variable);
    }
    let output = command.output().unwrap_or_else(|error| {
        wa_tool::fail(format!("Cannot run codex: {error}. Install the Codex CLI."))
    });
    let status = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if !status.contains("Logged in using ChatGPT") {
        wa_tool::fail(format!(
            "Codex must be logged in with ChatGPT (run `codex login`). `codex login status` says: {}",
            status.trim()
        ));
    }
}

fn prompt(args: &Args) -> String {
    let mut lines = vec![format!(
        "Generate {} PNG image(s) with your built-in image generation tool, each {}.",
        args.count,
        args.aspect.describe()
    )];
    if !args.image.is_empty() {
        lines.push("Use the attached image(s) as references for this request.".to_string());
    }
    lines.push(format!("Request: {}", args.prompt));
    lines.push(
        "Make each image a separate generation. Do not write files, run commands or ask questions. When done, reply with only: done."
            .to_string(),
    );
    lines.join("\n")
}

struct CodexRun {
    thread_id: Option<String>,
    /// "finished", "timed out", or the failed exit status.
    outcome: String,
    last_message: String,
    /// Error events from the stream, then the end of stderr.
    errors: String,
}

/// Run `codex exec --json` read-only in an empty folder and read its event stream.
fn run_codex(prompt: &str, references: &[PathBuf], workdir: &Path) -> CodexRun {
    let mut command = Command::new("codex");
    command
        .args([
            "exec",
            "--json",
            "--ephemeral",
            "--sandbox",
            "read-only",
            "--skip-git-repo-check",
            // A profile or config could route to an API key provider; pin the ChatGPT one.
            "--config",
            "model_provider=\"openai\"",
            "--cd",
        ])
        .arg(workdir);
    for reference in references {
        command.arg("--image").arg(reference);
    }
    command.arg("--").arg(prompt);
    for variable in API_KEY_VARIABLES {
        command.env_remove(variable);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| wa_tool::fail(format!("Cannot run codex: {error}")));

    let stdout_reader = read_in_background(child.stdout.take().expect("stdout is piped"));
    let stderr_reader = read_in_background(child.stderr.take().expect("stderr is piped"));
    let started = Instant::now();
    let outcome = loop {
        let status = child
            .try_wait()
            .unwrap_or_else(|error| wa_tool::fail(format!("codex: {error}")));
        if let Some(status) = status
            && status.success()
        {
            break "finished".to_string();
        }
        if let Some(status) = status {
            break format!("codex {status}");
        }
        if started.elapsed() > RUN_LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            break "timed out after 15 minutes".to_string();
        }
        std::thread::sleep(POLL_INTERVAL);
    };
    let stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();

    let events: Vec<Value> = stdout
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let thread_id = events
        .iter()
        .find(|event| event["type"] == "thread.started")
        .and_then(|event| event["thread_id"].as_str())
        .map(String::from);
    let last_message = events
        .iter()
        .rev()
        .find(|event| event["item"]["type"] == "agent_message")
        .and_then(|event| event["item"]["text"].as_str())
        .unwrap_or("(none)")
        .to_string();
    // Turn errors (quota, auth, refusal) arrive on stdout; config warnings are items and are skipped.
    let mut errors: Vec<String> = events
        .iter()
        .filter_map(|event| match event["type"].as_str() {
            Some("error") => event["message"].as_str(),
            Some("turn.failed") => event["error"]["message"].as_str(),
            _ => None,
        })
        .map(String::from)
        .collect();
    errors.push(tail(&stderr));
    CodexRun {
        thread_id,
        outcome,
        last_message,
        errors: errors.join("\n").trim().to_string(),
    }
}

fn read_in_background(mut stream: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stream.read_to_string(&mut text);
        text
    })
}

/// PNGs Codex saved for this thread, oldest first.
fn generated_images(thread_id: &str) -> Vec<PathBuf> {
    let codex_home = std::env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| wa_tool::home().join(".codex"));
    let folder = codex_home.join("generated_images").join(thread_id);
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return vec![];
    };
    let mut images: Vec<(std::time::SystemTime, PathBuf)> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .map(|path| {
            let modified = path
                .metadata()
                .and_then(|meta| meta.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (modified, path)
        })
        .collect();
    images.sort();
    images.into_iter().map(|(_, path)| path).collect()
}

fn tail(text: &str) -> String {
    let characters: Vec<char> = text.trim().chars().collect();
    let start = characters.len().saturating_sub(ERROR_TAIL_CHARS);
    characters[start..].iter().collect()
}
