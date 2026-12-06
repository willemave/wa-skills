//! Search and read Reddit with an app-only OAuth token. Read-only.

use base64::Engine;
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const API: &str = "https://oauth.reddit.com";
const TOKEN_URL: &str = "https://www.reddit.com/api/v1/access_token";
const PAGE_SIZE_MAX: u32 = 100;
/// Renew the cached token this long before Reddit says it expires.
const TOKEN_MARGIN_SECONDS: i64 = 300;
const SELFTEXT_PREVIEW_CHARS: usize = 400;

/// Search and read Reddit.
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
    /// Search posts, across Reddit or in one subreddit.
    Search {
        query: String,
        /// Limit to one subreddit (name without r/).
        #[arg(short = 'r', long)]
        sub: Option<String>,
        #[arg(short, long, value_enum, default_value_t = Sort::Relevance)]
        sort: Sort,
        #[arg(short, long, value_enum, default_value_t = Time::All)]
        time: Time,
        /// Number of posts, 1 to 500.
        #[arg(short, long, default_value_t = 25, value_parser = clap::value_parser!(u32).range(1..=500))]
        max: u32,
    },
    /// Show a post and its top comments, by URL or id.
    Thread {
        url_or_id: String,
        /// Number of comments to fetch, counted at all depths, 1 to 500.
        #[arg(short, long, default_value_t = 50, value_parser = clap::value_parser!(u32).range(1..=500))]
        comments: u32,
        /// Reply depth to include, 1 to 10.
        #[arg(short, long, default_value_t = 3, value_parser = clap::value_parser!(u32).range(1..=10))]
        depth: u32,
    },
    /// List a subreddit's posts.
    Sub {
        name: String,
        #[arg(short, long, value_enum, default_value_t = Listing::Hot)]
        sort: Listing,
        /// Time window for --sort top.
        #[arg(short, long, value_enum, default_value_t = Time::Week)]
        time: Time,
        #[arg(short, long, default_value_t = 25, value_parser = clap::value_parser!(u32).range(1..=500))]
        max: u32,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Sort {
    Relevance,
    Hot,
    Top,
    New,
    Comments,
}

#[derive(Clone, Copy, ValueEnum)]
enum Listing {
    Hot,
    New,
    Top,
    Rising,
}

#[derive(Clone, Copy, ValueEnum)]
enum Time {
    Hour,
    Day,
    Week,
    Month,
    Year,
    All,
}

fn value_name(value: impl ValueEnum) -> String {
    value
        .to_possible_value()
        .expect("no skipped variants")
        .get_name()
        .to_string()
}

fn main() {
    let args = Args::parse();
    let reddit = Reddit::connect();
    match args.command {
        Command::Search {
            query,
            sub,
            sort,
            time,
            max,
        } => {
            let (path, restrict) = match &sub {
                Some(name) => (format!("/r/{}/search", name.trim_start_matches("r/")), "1"),
                None => ("/search".to_string(), "0"),
            };
            let (sort, time) = (value_name(sort), value_name(time));
            let query = [
                ("q", query.as_str()),
                ("sort", sort.as_str()),
                ("t", time.as_str()),
                ("restrict_sr", restrict),
                ("type", "link"),
            ];
            print_posts(&reddit.listing(&path, &query, max), args.json);
        }
        Command::Sub {
            name,
            sort,
            time,
            max,
        } => {
            let path = format!("/r/{}/{}", name.trim_start_matches("r/"), value_name(sort));
            let time = value_name(time);
            print_posts(
                &reddit.listing(&path, &[("t", time.as_str())], max),
                args.json,
            );
        }
        Command::Thread {
            url_or_id,
            comments,
            depth,
        } => {
            let (limit, depth) = (comments.to_string(), depth.to_string());
            let body = reddit.get(
                &format!("/comments/{}", post_id(&url_or_id)),
                &[
                    ("limit", limit.as_str()),
                    ("depth", depth.as_str()),
                    ("sort", "top"),
                ],
            );
            let post = normalize_post(&body[0]["data"]["children"][0]["data"]);
            let mut flat = vec![];
            flatten_comments(&body[1]["data"]["children"], 0, &mut flat);
            if args.json {
                wa_tool::print_json(&json!({ "post": post, "comments": flat }));
                return;
            }
            print_post(&post, true);
            for comment in &flat {
                let indent = "  ".repeat(comment["depth"].as_u64().unwrap_or(0) as usize);
                println!(
                    "{indent}u/{} · {} points",
                    comment["author"].as_str().unwrap_or("?"),
                    comment["score"]
                );
                for line in comment["body"]
                    .as_str()
                    .unwrap_or("")
                    .lines()
                    .filter(|line| !line.trim().is_empty())
                {
                    println!("{indent}  {line}");
                }
            }
        }
    }
}

struct Reddit {
    agent: wa_tool::ureq::Agent,
    auth: String,
    user_agent: String,
    /// Token cache file, removed when Reddit rejects the token.
    cache: PathBuf,
}

impl Reddit {
    /// Use the cached app token, or get a new one with the client credentials grant.
    fn connect() -> Reddit {
        let agent = wa_tool::agent();
        let user_agent = wa_tool::secret(&["REDDIT_USER_AGENT"]);
        let client_id = wa_tool::secret(&["REDDIT_CLIENT_ID"]);
        // One file per client id, so new app credentials never reuse an old token.
        let cache = cache_dir().join(format!("reddit-token-{client_id}.json"));
        let now = unix_now();
        let cached: Value = std::fs::read_to_string(&cache)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        if let (Some(token), Some(expires_at)) = (
            cached["access_token"].as_str(),
            cached["expires_at"].as_i64(),
        ) && expires_at - TOKEN_MARGIN_SECONDS > now
        {
            return Reddit {
                agent,
                auth: format!("Bearer {token}"),
                user_agent,
                cache,
            };
        }

        let client = format!("{client_id}:{}", wa_tool::secret(&["REDDIT_CLIENT_SECRET"]));
        let basic = base64::engine::general_purpose::STANDARD.encode(client);
        let response = agent
            .post(TOKEN_URL)
            .header("Authorization", &format!("Basic {basic}"))
            .header("User-Agent", &user_agent)
            .send_form([("grant_type", "client_credentials")]);
        let token = wa_tool::json(response, "Reddit token request");
        let Some(access_token) = token["access_token"].as_str() else {
            wa_tool::fail(format!("Reddit token request failed: {token}"));
        };
        let expires_at = now + token["expires_in"].as_i64().unwrap_or(3600);
        let record = json!({ "access_token": access_token, "expires_at": expires_at });
        write_private(&cache, &record.to_string());
        Reddit {
            agent,
            auth: format!("Bearer {access_token}"),
            user_agent,
            cache,
        }
    }

    fn get(&self, path: &str, query: &[(&str, &str)]) -> Value {
        let response = self
            .agent
            .get(format!("{API}{path}"))
            .header("Authorization", &self.auth)
            .header("User-Agent", &self.user_agent)
            .query("raw_json", "1")
            .query_pairs(query.iter().copied())
            .call();
        // Reddit answers a revoked or bad token with 401, or with a 403 "Blocked" page.
        // Drop the cached token so the next run gets a new one.
        if matches!(&response, Ok(reply) if matches!(reply.status().as_u16(), 401 | 403)) {
            let _ = std::fs::remove_file(&self.cache);
            eprintln!(
                "Reddit refused the request. The cached token is cleared; the next run gets a new one."
            );
        }
        wa_tool::json(response, &format!("Reddit GET {path}"))
    }

    /// Follow `after` pages until `max` posts are collected or the listing ends.
    fn listing(&self, path: &str, query: &[(&str, &str)], max: u32) -> Vec<Value> {
        let mut posts = vec![];
        let mut after = String::new();
        while posts.len() < max as usize {
            let limit = (max as usize - posts.len())
                .min(PAGE_SIZE_MAX as usize)
                .to_string();
            let mut params = query.to_vec();
            params.push(("limit", limit.as_str()));
            if !after.is_empty() {
                params.push(("after", after.as_str()));
            }
            let body = self.get(path, &params);
            let children = body["data"]["children"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            posts.extend(children.iter().map(|child| normalize_post(&child["data"])));
            match body["data"]["after"].as_str() {
                Some(next) if !children.is_empty() => after = next.to_string(),
                _ => break,
            }
        }
        posts.truncate(max as usize);
        posts
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}

/// ~/.cache/wa-tools, created on first use.
fn cache_dir() -> PathBuf {
    let dir = wa_tool::home().join(".cache/wa-tools");
    std::fs::create_dir_all(&dir)
        .unwrap_or_else(|error| wa_tool::fail(format!("Cannot create {}: {error}", dir.display())));
    dir
}

/// "YYYY-MM-DD HH:MM" in UTC, using Howard Hinnant's days-to-civil algorithm.
fn utc_minute(unix_seconds: i64) -> String {
    let days = unix_seconds.div_euclid(86_400);
    let seconds_of_day = unix_seconds.rem_euclid(86_400);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        seconds_of_day / 3600,
        seconds_of_day % 3600 / 60
    )
}

/// Write a file only the current user can read; it holds a bearer token.
fn write_private(path: &Path, contents: &str) {
    use std::os::unix::fs::OpenOptionsExt;
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)
        .and_then(|mut file| std::io::Write::write_all(&mut file, contents.as_bytes()));
    if let Err(error) = written {
        eprintln!(
            "Cannot cache the Reddit token in {}: {error}",
            path.display()
        );
    }
}

/// One post in our stable output shape.
fn normalize_post(post: &Value) -> Value {
    let permalink = post["permalink"].as_str().unwrap_or("");
    let link = post["url"]
        .as_str()
        .filter(|url| !post["is_self"].as_bool().unwrap_or(false) && !url.is_empty());
    json!({
        "id": post["id"],
        "subreddit": post["subreddit"],
        "title": post["title"],
        "author": post["author"],
        "score": post["score"],
        "num_comments": post["num_comments"],
        "created_utc": post["created_utc"].as_f64().map(|seconds| utc_minute(seconds as i64)),
        "url": format!("https://www.reddit.com{permalink}"),
        "link": link,
        "selftext": post["selftext"],
    })
}

/// Depth-first list of comments with their depth; skips "load more" stubs.
fn flatten_comments(children: &Value, depth: u64, out: &mut Vec<Value>) {
    for child in children.as_array().into_iter().flatten() {
        if child["kind"] != "t1" {
            continue;
        }
        let data = &child["data"];
        out.push(json!({ "depth": depth, "author": data["author"], "score": data["score"], "body": data["body"], "id": data["id"] }));
        if data["replies"].is_object() {
            flatten_comments(&data["replies"]["data"]["children"], depth + 1, out);
        }
    }
}

fn print_posts(posts: &[Value], as_json: bool) {
    if as_json {
        wa_tool::print_json(&Value::Array(posts.to_vec()));
        return;
    }
    for post in posts {
        print_post(post, false);
    }
}

fn print_post(post: &Value, full_text: bool) {
    println!(
        "r/{} · {} points · {} comments · u/{} · {}",
        post["subreddit"].as_str().unwrap_or("?"),
        post["score"],
        post["num_comments"],
        post["author"].as_str().unwrap_or("?"),
        post["created_utc"].as_str().unwrap_or(""),
    );
    println!("{}", post["title"].as_str().unwrap_or(""));
    if let Some(link) = post["link"].as_str() {
        println!("{link}");
    }
    let selftext = post["selftext"].as_str().unwrap_or("");
    if full_text && !selftext.is_empty() {
        println!("{selftext}");
    } else if !selftext.is_empty() {
        println!("{}", wa_tool::one_line(selftext, SELFTEXT_PREVIEW_CHARS));
    }
    println!("{}\n", post["url"].as_str().unwrap_or(""));
}

/// The base-36 post id from a reddit.com or redd.it URL, a `t3_` name, or a bare id.
fn post_id(url_or_id: &str) -> String {
    let value = url_or_id.trim();
    let url_rest = value
        .split_once("/comments/")
        .or_else(|| value.split_once("redd.it/"));
    let candidate = match url_rest {
        Some((_, rest)) => rest.split(['/', '?', '#']).next().unwrap_or(""),
        None => value.trim_start_matches("t3_"),
    };
    if candidate.is_empty()
        || !candidate
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
    {
        wa_tool::fail(format!("{url_or_id}: not a Reddit post URL or id."));
    }
    candidate.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_post_ids() {
        assert_eq!(
            post_id("https://www.reddit.com/r/rust/comments/1abc2d/some_title/"),
            "1abc2d"
        );
        assert_eq!(post_id("https://redd.it/1abc2d"), "1abc2d");
        assert_eq!(post_id("t3_1abc2d"), "1abc2d");
        assert_eq!(post_id("1abc2d"), "1abc2d");
    }

    #[test]
    fn formats_utc_minutes() {
        assert_eq!(utc_minute(0), "1970-01-01 00:00");
        assert_eq!(utc_minute(951_782_400), "2000-02-29 00:00");
        assert_eq!(utc_minute(1_796_533_565), "2026-12-06 05:06");
    }
}
