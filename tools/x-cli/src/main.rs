//! Read X (Twitter) through the API v2 with an app bearer token. Read-only.

use clap::{Parser, Subcommand};
use serde_json::{Value, json};

const API: &str = "https://api.x.com/2";
const TWEET_FIELDS: &str = "created_at,public_metrics,author_id,conversation_id,note_tweet,lang";
const USER_FIELDS: &str =
    "username,name,description,created_at,public_metrics,verified,location,url";
const PAGE_SIZE_MAX: usize = 100;
/// Smallest `max_results` each endpoint accepts.
const SEARCH_PAGE_MIN: usize = 10;
const TIMELINE_PAGE_MIN: usize = 5;
/// Upper bound on pages per command, so a run of empty pages cannot loop for long.
const PAGES_MAX: usize = 20;

/// Read X (Twitter): search, tweets, threads, users and timelines.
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
    /// Search posts from the last 7 days. Supports X query operators (from:, -is:retweet, lang:, ...).
    Search {
        query: String,
        /// Number of posts, 10 to 1000.
        #[arg(short, long, default_value_t = 20, value_parser = clap::value_parser!(u32).range(10..=1000))]
        max: u32,
        /// Order by most relevant instead of most recent.
        #[arg(long)]
        relevant: bool,
    },
    /// Show one post, by id or URL.
    Tweet { id_or_url: String },
    /// Show a post and the replies in its conversation (last 7 days only).
    Thread {
        id_or_url: String,
        #[arg(short, long, default_value_t = 50, value_parser = clap::value_parser!(u32).range(10..=1000))]
        max: u32,
    },
    /// Show a user's profile.
    User { username: String },
    /// Show a user's recent posts.
    Timeline {
        username: String,
        /// Number of posts, 5 to 1000.
        #[arg(short, long, default_value_t = 20, value_parser = clap::value_parser!(u32).range(5..=1000))]
        max: u32,
        /// Include replies and reposts.
        #[arg(long)]
        all: bool,
    },
}

fn main() {
    let args = Args::parse();
    let x = X {
        agent: wa_tool::agent(),
        auth: format!(
            "Bearer {}",
            wa_tool::secret(&["X_BEARER_TOKEN", "X_APP_BEARER_TOKEN"])
        ),
    };
    match args.command {
        Command::Search {
            query,
            max,
            relevant,
        } => {
            let order = if relevant { "relevancy" } else { "recency" };
            let tweets = x.tweets(
                "/tweets/search/recent",
                &[("query", query.as_str()), ("sort_order", order)],
                max,
                SEARCH_PAGE_MIN,
            );
            print_tweets(&tweets, args.json);
        }
        Command::Tweet { id_or_url } => {
            let tweet = x.tweet(&tweet_id(&id_or_url));
            print_tweets(&[tweet], args.json);
        }
        Command::Thread { id_or_url, max } => {
            let given = x.tweet(&tweet_id(&id_or_url));
            let conversation_id = given["conversation_id"].as_str().unwrap_or("").to_string();
            let root = if given["id"] == conversation_id {
                given
            } else {
                x.tweet(&conversation_id)
            };
            let query = format!("conversation_id:{conversation_id}");
            let mut replies = x.tweets(
                "/tweets/search/recent",
                &[("query", query.as_str())],
                max,
                SEARCH_PAGE_MIN,
            );
            replies.retain(|reply| reply["id"] != root["id"]);
            replies.reverse();
            print_tweets(&[vec![root], replies].concat(), args.json);
        }
        Command::User { username } => {
            let user = x.user(&username);
            if args.json {
                wa_tool::print_json(&user);
            } else {
                print_user(&user);
            }
        }
        Command::Timeline { username, max, all } => {
            let user = x.user(&username);
            let path = format!("/users/{}/tweets", user["id"].as_str().unwrap_or(""));
            let mut query = vec![];
            if !all {
                query.push(("exclude", "replies,retweets"));
            }
            print_tweets(&x.tweets(&path, &query, max, TIMELINE_PAGE_MIN), args.json);
        }
    }
}

struct X {
    agent: wa_tool::ureq::Agent,
    auth: String,
}

impl X {
    fn get(&self, path: &str, query: &[(&str, &str)]) -> Value {
        let response = self
            .agent
            .get(format!("{API}{path}"))
            .header("Authorization", &self.auth)
            .query_pairs(query.iter().copied())
            .call();
        let body = wa_tool::json(response, &format!("X GET {path}"));
        if body.get("data").is_none()
            && let Some(errors) = body.get("errors")
        {
            wa_tool::fail(format!("X GET {path}: {errors}"));
        }
        body
    }

    fn tweet(&self, id: &str) -> Value {
        let body = self.get(
            &format!("/tweets/{id}"),
            &[
                ("tweet.fields", TWEET_FIELDS),
                ("expansions", "author_id"),
                ("user.fields", "username,name"),
            ],
        );
        normalize_tweet(&body["data"], &authors(&body))
    }

    fn user(&self, username: &str) -> Value {
        let username = username.trim_start_matches('@');
        self.get(
            &format!("/users/by/username/{username}"),
            &[("user.fields", USER_FIELDS)],
        )["data"]
            .clone()
    }

    /// Follow `next_token` pages until `max` posts are collected, the results end,
    /// or PAGES_MAX pages are read.
    fn tweets(&self, path: &str, query: &[(&str, &str)], max: u32, page_min: usize) -> Vec<Value> {
        let max = max as usize;
        let mut collected = vec![];
        let mut next_token: Option<String> = None;
        for _ in 0..PAGES_MAX {
            let page_size = (max - collected.len())
                .clamp(page_min, PAGE_SIZE_MAX)
                .to_string();
            let mut params: Vec<(&str, &str)> = query.to_vec();
            params.extend([
                ("max_results", page_size.as_str()),
                ("tweet.fields", TWEET_FIELDS),
                ("expansions", "author_id"),
                ("user.fields", "username,name"),
            ]);
            if let Some(token) = next_token.as_deref() {
                params.push(("pagination_token", token));
            }
            let body = self.get(path, &params);
            let users = authors(&body);
            collected.extend(
                body["data"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|tweet| normalize_tweet(tweet, &users)),
            );
            next_token = body["meta"]["next_token"].as_str().map(String::from);
            if next_token.is_none() || collected.len() >= max {
                break;
            }
        }
        collected.truncate(max);
        collected
    }
}

/// Map author id to user object from a response's `includes.users`.
fn authors(body: &Value) -> Vec<Value> {
    body["includes"]["users"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

/// One post in our stable output shape, with the full text of long posts.
fn normalize_tweet(tweet: &Value, users: &[Value]) -> Value {
    let author = users
        .iter()
        .find(|user| user["id"] == tweet["author_id"])
        .cloned()
        .unwrap_or(Value::Null);
    let username = author["username"].as_str().unwrap_or("i");
    let id = tweet["id"].as_str().unwrap_or("");
    let text = tweet["note_tweet"]["text"]
        .as_str()
        .or(tweet["text"].as_str())
        .unwrap_or("");
    json!({
        "id": id,
        "url": format!("https://x.com/{username}/status/{id}"),
        "author": { "username": author["username"], "name": author["name"] },
        "created_at": tweet["created_at"],
        "text": text,
        "metrics": tweet["public_metrics"],
        "conversation_id": tweet["conversation_id"],
        "lang": tweet["lang"],
    })
}

fn print_tweets(tweets: &[Value], as_json: bool) {
    if as_json {
        wa_tool::print_json(&Value::Array(tweets.to_vec()));
        return;
    }
    for tweet in tweets {
        let metrics = &tweet["metrics"];
        println!(
            "@{} ({}) · {} · ♥{} ↻{} 💬{}",
            tweet["author"]["username"].as_str().unwrap_or("?"),
            tweet["author"]["name"].as_str().unwrap_or(""),
            tweet["created_at"]
                .as_str()
                .unwrap_or("")
                .replace('T', " ")
                .get(..16)
                .unwrap_or(""),
            metrics["like_count"],
            metrics["retweet_count"],
            metrics["reply_count"],
        );
        println!("{}", tweet["text"].as_str().unwrap_or(""));
        println!("{}\n", tweet["url"].as_str().unwrap_or(""));
    }
}

fn print_user(user: &Value) {
    let metrics = &user["public_metrics"];
    println!(
        "{} (@{})",
        user["name"].as_str().unwrap_or(""),
        user["username"].as_str().unwrap_or("")
    );
    if let Some(description) = user["description"].as_str().filter(|text| !text.is_empty()) {
        println!("{description}");
    }
    println!(
        "{} followers · {} following · {} posts · joined {}",
        metrics["followers_count"],
        metrics["following_count"],
        metrics["tweet_count"],
        user["created_at"]
            .as_str()
            .unwrap_or("")
            .get(..10)
            .unwrap_or(""),
    );
    println!("https://x.com/{}", user["username"].as_str().unwrap_or(""));
}

/// The numeric id from a post URL (x.com or twitter.com) or a bare id.
fn tweet_id(id_or_url: &str) -> String {
    let candidate = match id_or_url.split_once("/status/") {
        Some((_, rest)) => rest.split(['/', '?', '#']).next().unwrap_or(""),
        None => id_or_url.trim(),
    };
    if candidate.is_empty()
        || !candidate
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        wa_tool::fail(format!(
            "{id_or_url}: not a post id or x.com/twitter.com status URL."
        ));
    }
    candidate.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ids_and_urls() {
        assert_eq!(tweet_id("123"), "123");
        assert_eq!(tweet_id("https://x.com/simonw/status/456?s=20"), "456");
        assert_eq!(tweet_id("https://twitter.com/a/status/789/photo/1"), "789");
    }
}
