//! Make designed HTML pages with the Juice API (https://tryjuice.ai/llms.txt).

use base64::Engine;
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const API: &str = "https://api.tryjuice.ai/v1";
const POLL_INTERVAL: Duration = Duration::from_secs(5);
const WAIT_LIMIT: Duration = Duration::from_secs(15 * 60);

/// Make designed HTML pages with Juice.
#[derive(Parser)]
#[command(version)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Make a page and save it as HTML.
    Generate {
        prompt: String,
        /// With --count, files are named juice-1.html, juice-2.html, ...
        #[arg(short, long, default_value = "juice.html")]
        output: PathBuf,
        /// Logo, photo or screenshot: https URL, data URL or local file. Up to 4.
        #[arg(short, long)]
        image: Vec<String>,
        /// Id of a finished generation to build on. Up to 5.
        #[arg(short, long)]
        reference: Vec<String>,
        /// Number of designs to make, 1 to 4.
        #[arg(short = 'n', long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=4))]
        count: u8,
        /// Model id, for example juice-latest.
        #[arg(short, long)]
        model: Option<String>,
        /// Print the ids and exit.
        #[arg(long)]
        no_wait: bool,
    },
    /// Wait for generations and save their pages.
    Save {
        #[arg(required = true)]
        ids: Vec<String>,
        #[arg(short, long, default_value = "juice.html")]
        output: PathBuf,
    },
    /// Show a generation as JSON.
    Get { id: String },
    /// Make a public link to a page.
    Share { id: String },
    /// Cancel a generation.
    Cancel { id: String },
    /// Delete a generation and its hosted images.
    Delete { id: String },
    /// List recent generations.
    List,
    /// Show the API key's account and limits.
    Me,
}

fn main() {
    let command = Args::parse().command;
    let key = wa_tool::secret(&["JUICE_API_KEY", "JUICE_AI"]);
    let juice = Juice {
        agent: wa_tool::agent(),
        auth: format!("Bearer {key}"),
    };
    match command {
        Command::Generate {
            prompt,
            output,
            image,
            reference,
            count,
            model,
            no_wait,
        } => {
            let mut body = json!({ "prompt": prompt });
            if !image.is_empty() {
                body["images"] = image
                    .iter()
                    .map(|value| Value::String(image_url(value)))
                    .collect();
            }
            if !reference.is_empty() {
                body["reference_ids"] = json!(reference);
            }
            if count > 1 {
                body["count"] = json!(count);
            }
            if let Some(model) = model {
                body["model"] = json!(model);
            }
            let created = juice.post("/generations", &body);
            let jobs = match created["object"].as_str() {
                Some("list") => created["data"].as_array().cloned().unwrap_or_default(),
                _ => vec![created],
            };
            let ids: Vec<String> = jobs
                .iter()
                .filter_map(|job| job["id"].as_str().map(String::from))
                .collect();
            if ids.is_empty() {
                wa_tool::fail(format!(
                    "Juice returned no generation ids: {}",
                    Value::Array(jobs)
                ));
            }
            eprintln!(
                "Started {}. A page takes about 1 to 3 minutes.",
                ids.join(" ")
            );
            if no_wait {
                println!("{}", json!({ "ids": ids }));
                return;
            }
            std::process::exit(juice.save(&ids, &output));
        }
        Command::Save { ids, output } => std::process::exit(juice.save(&ids, &output)),
        Command::Get { id } => wa_tool::print_json(&juice.get(&format!("/generations/{id}"))),
        Command::Share { id } => {
            wa_tool::print_json(&juice.post(&format!("/generations/{id}/share"), &json!({})))
        }
        Command::Cancel { id } => {
            wa_tool::print_json(&juice.post(&format!("/generations/{id}/cancel"), &json!({})))
        }
        Command::Delete { id } => {
            let path = format!("/generations/{id}");
            let response = juice
                .agent
                .delete(format!("{API}{path}"))
                .header("Authorization", &juice.auth)
                .call();
            wa_tool::print_json(&wa_tool::json(response, &format!("Juice DELETE {path}")));
        }
        Command::List => wa_tool::print_json(&juice.get("/generations")),
        Command::Me => wa_tool::print_json(&juice.get("/me")),
    }
}

struct Juice {
    agent: wa_tool::ureq::Agent,
    auth: String,
}

impl Juice {
    fn get_text(&self, path: &str) -> String {
        let response = self
            .agent
            .get(format!("{API}{path}"))
            .header("Authorization", &self.auth)
            .call();
        wa_tool::text(response, &format!("Juice GET {path}"))
    }

    fn get(&self, path: &str) -> Value {
        serde_json::from_str(&self.get_text(path)).unwrap_or_else(|error| {
            wa_tool::fail(format!(
                "Juice GET {path}: the response is not JSON: {error}"
            ))
        })
    }

    fn post(&self, path: &str, body: &Value) -> Value {
        let response = self
            .agent
            .post(format!("{API}{path}"))
            .header("Authorization", &self.auth)
            .send_json(body);
        wa_tool::json(response, &format!("Juice POST {path}"))
    }

    /// Poll until the generation leaves pending/processing, or exit after WAIT_LIMIT.
    fn wait_for(&self, id: &str) -> Value {
        let started = Instant::now();
        let mut job = self.get(&format!("/generations/{id}"));
        while matches!(job["status"].as_str(), Some("pending" | "processing")) {
            if started.elapsed() > WAIT_LIMIT {
                wa_tool::fail(format!(
                    "{id} is still {}. Run: juice save {id}",
                    job["status"].as_str().unwrap_or("?")
                ));
            }
            std::thread::sleep(POLL_INTERVAL);
            job = self.get(&format!("/generations/{id}"));
            eprintln!("{id}: {}", job["status"].as_str().unwrap_or("?"));
        }
        job
    }

    /// Wait for each generation and save its page. Returns the number that failed.
    fn save(&self, ids: &[String], output: &Path) -> i32 {
        let mut failures = 0;
        for (index, id) in ids.iter().enumerate() {
            let job = self.wait_for(id);
            if job["status"] != "completed" {
                eprintln!(
                    "{id}: {}. {}",
                    job["status"].as_str().unwrap_or("?"),
                    job["error"]["message"].as_str().unwrap_or("")
                );
                failures += 1;
                continue;
            }
            let path = numbered_path(output, index + 1, ids.len());
            let html = self.get_text(&format!("/generations/{id}/html"));
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                std::fs::create_dir_all(parent).unwrap_or_else(|error| {
                    wa_tool::fail(format!("Cannot create {}: {error}", parent.display()))
                });
            }
            std::fs::write(&path, html).unwrap_or_else(|error| {
                wa_tool::fail(format!("Cannot write {}: {error}", path.display()))
            });
            println!(
                "{}",
                json!({ "id": id, "title": job["title"], "file": path.display().to_string() })
            );
        }
        failures
    }
}

/// `page.html` for one file; `page-1.html`, `page-2.html`, ... for several.
fn numbered_path(output: &Path, number: usize, total: usize) -> PathBuf {
    if total == 1 {
        return output.to_path_buf();
    }
    let stem = output.file_stem().unwrap_or_default().to_string_lossy();
    let name = match output.extension() {
        Some(extension) => format!("{stem}-{number}.{}", extension.to_string_lossy()),
        None => format!("{stem}-{number}"),
    };
    output.with_file_name(name)
}

/// Pass https and data URLs through; turn a local image file into a data URL.
fn image_url(value: &str) -> String {
    if value.starts_with("https://") || value.starts_with("data:") {
        return value.to_string();
    }
    let path = Path::new(value);
    let extension = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let mime_type = match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "avif" => "image/avif",
        _ => wa_tool::fail(format!(
            "{value}: not an https URL, data URL or PNG/JPEG/WebP/GIF/AVIF file."
        )),
    };
    let bytes = std::fs::read(path)
        .unwrap_or_else(|error| wa_tool::fail(format!("Cannot read {value}: {error}")));
    format!(
        "data:{mime_type};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_files_only_for_several() {
        assert_eq!(
            numbered_path(Path::new("out/page.html"), 1, 1),
            PathBuf::from("out/page.html")
        );
        assert_eq!(
            numbered_path(Path::new("out/page.html"), 2, 3),
            PathBuf::from("out/page-2.html")
        );
    }
}
