//! Shared plumbing for the wa-skills command line tools: credentials, HTTP and errors.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;
pub use ureq;

/// Credential files read after the process environment, in order.
const SECRET_FILES: [&str; 2] = [".env", "Development/news_app/.env"];
const USER_AGENT: &str = concat!("wa-tools/", env!("CARGO_PKG_VERSION"));
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const ERROR_BODY_LIMIT_CHARS: usize = 500;

/// Print a message to stderr and exit with status 1.
pub fn fail(message: impl std::fmt::Display) -> ! {
    eprintln!("{message}");
    std::process::exit(1)
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| fail("HOME is not set."))
}

/// The first of `names` found in the environment, then in ~/.env, then in the Newsly .env.
pub fn secret(names: &[&str]) -> String {
    for name in names {
        if let Ok(value) = std::env::var(name)
            && !value.is_empty()
        {
            return value;
        }
    }
    for file in SECRET_FILES {
        let path = home().join(file);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => fail(format!("Cannot read {}: {error}", path.display())),
        };
        for name in names {
            if let Some(value) = dotenv_value(&text, name) {
                return value;
            }
        }
    }
    fail(format!(
        "Set {} in the environment, ~/.env or ~/Development/news_app/.env.",
        names.join(" or ")
    ))
}

/// The value of `name` in .env text. Handles `export`, quotes and trailing comments.
fn dotenv_value(text: &str, name: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        let line = line.strip_prefix("export ").unwrap_or(line);
        let Some((key, raw)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != name {
            continue;
        }
        let raw = raw.trim();
        let value = match raw.chars().next() {
            Some(quote @ ('"' | '\'')) => raw[1..].split(quote).next().unwrap_or(""),
            _ => raw.split(" #").next().unwrap_or("").trim(),
        };
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

/// An HTTP agent with our User-Agent and timeout. Non-2xx responses are returned, not raised,
/// so `json` and `text` can show the API's own error message.
pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(USER_AGENT)
        .timeout_global(Some(REQUEST_TIMEOUT))
        .http_status_as_error(false)
        .build()
        .into()
}

/// Read a response body as text, exiting with the API error when the status is not 2xx.
pub fn text(response: Result<ureq::http::Response<ureq::Body>, ureq::Error>, what: &str) -> String {
    let mut response = response.unwrap_or_else(|error| fail(format!("{what} failed: {error}")));
    let status = response.status();
    let body = response
        .body_mut()
        .with_config()
        .limit(64 * 1024 * 1024)
        .read_to_string()
        .unwrap_or_else(|error| fail(format!("{what}: cannot read the response: {error}")));
    if !status.is_success() {
        let detail: String = body.chars().take(ERROR_BODY_LIMIT_CHARS).collect();
        fail(format!("{what} failed with {status}. {detail}"));
    }
    body
}

/// Read a response body as JSON, exiting with the API error when the status is not 2xx.
pub fn json(response: Result<ureq::http::Response<ureq::Body>, ureq::Error>, what: &str) -> Value {
    let body = text(response, what);
    serde_json::from_str(&body)
        .unwrap_or_else(|error| fail(format!("{what}: the response is not JSON: {error}")))
}

pub fn print_json(value: &Value) {
    println!(
        "{}",
        serde_json::to_string_pretty(value).expect("a JSON value always serializes")
    );
}

/// Collapse whitespace and cut `text` to `limit` characters, for one-line listings.
pub fn one_line(text: &str, limit: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= limit {
        return flat;
    }
    let cut: String = flat.chars().take(limit.saturating_sub(1)).collect();
    format!("{cut}…")
}

/// `page.html` for one file; `page-1.html`, `page-2.html`, ... for several.
pub fn numbered_path(output: &Path, number: usize, total: usize) -> PathBuf {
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

/// Write `contents` to `path`, creating its folder first.
pub fn write_file(path: &Path, contents: &[u8]) {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)
            .unwrap_or_else(|error| fail(format!("Cannot create {}: {error}", parent.display())));
    }
    std::fs::write(path, contents)
        .unwrap_or_else(|error| fail(format!("Cannot write {}: {error}", path.display())));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_dotenv_forms() {
        let text = "A=plain # note\nexport B=\"quoted value\"\nC='single'\nD=\n";
        assert_eq!(dotenv_value(text, "A").as_deref(), Some("plain"));
        assert_eq!(dotenv_value(text, "B").as_deref(), Some("quoted value"));
        assert_eq!(dotenv_value(text, "C").as_deref(), Some("single"));
        assert_eq!(dotenv_value(text, "D"), None);
        assert_eq!(dotenv_value(text, "E"), None);
    }

    #[test]
    fn one_line_cuts_long_text() {
        assert_eq!(one_line("a  b\nc", 10), "a b c");
        assert_eq!(one_line("abcdefghij", 5), "abcd…");
    }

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
