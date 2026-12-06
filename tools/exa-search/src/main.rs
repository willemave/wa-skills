use clap::{Parser, ValueEnum};
use serde_json::{Value, json};

const SEARCH_URL: &str = "https://api.exa.ai/search";
const SNIPPET_CHARS: usize = 300;

/// Search the public web with Exa.
#[derive(Parser)]
#[command(version)]
struct Args {
    query: String,
    /// Number of results, 1 to 100.
    #[arg(short, long, default_value_t = 10, value_parser = clap::value_parser!(u32).range(1..=100))]
    max_results: u32,
    #[arg(short, long, value_enum, default_value_t = Format::Simple)]
    format: Format,
}

#[derive(Clone, ValueEnum)]
enum Format {
    Simple,
    Json,
}

fn main() {
    let args = Args::parse();
    let body = json!({
        "query": args.query,
        "numResults": args.max_results,
        "contents": { "highlights": { "numSentences": 3, "highlightsPerUrl": 1 } },
    });
    let response = wa_tool::agent()
        .post(SEARCH_URL)
        .header("x-api-key", &wa_tool::secret(&["EXA_API_KEY", "EXA"]))
        .send_json(&body);
    let data = wa_tool::json(response, "Exa search");
    let results: Vec<Value> = data["results"]
        .as_array()
        .into_iter()
        .flatten()
        .map(result)
        .collect();

    match args.format {
        Format::Json => wa_tool::print_json(&Value::Array(results)),
        Format::Simple => {
            for (index, item) in results.iter().enumerate() {
                println!(
                    "{}. {}\n   {}",
                    index + 1,
                    item["title"].as_str().unwrap_or(""),
                    item["url"].as_str().unwrap_or("")
                );
                if let Some(snippet) = item["snippet"].as_str() {
                    println!("   {snippet}");
                }
                println!();
            }
        }
    }
}

/// One Exa result in our stable output shape.
fn result(item: &Value) -> Value {
    let url = item["url"].as_str().unwrap_or("");
    let domain = url
        .split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap_or("");
    json!({
        "url": url,
        "title": item["title"],
        "snippet": item["highlights"][0].as_str().map(|text| wa_tool::one_line(text, SNIPPET_CHARS)),
        "domain": domain,
        "published_date": item["publishedDate"],
        "author": item["author"],
    })
}
