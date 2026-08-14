mod api;
mod stats;
mod types;

use api::{handle_stream, parse_search_response, print_error_and_exit, print_json};
use clap::Parser;
use stats::{load_stats, record_search};
use std::env;
use types::{Args, Content, GenerationConfig, Part, RequestBody, Tool};

#[tokio::main]
async fn main() {
    let args = Args::parse();

    if args.stats {
        let stats = load_stats();
        print_json(&stats, args.compact);
        return;
    }

    let query_str = args.query.join(" ");

    let api_key = args
        .api_key
        .or_else(|| env::var("GOOGLE_API_KEY").ok())
        .filter(|k| !k.trim().is_empty());

    let api_key = match api_key {
        Some(k) => k,
        None => {
            print_error_and_exit(
                "Missing Gemini API key. Set GEMINI_API_KEY or GOOGLE_API_KEY environment variable or pass --api-key.",
                args.compact,
            );
        }
    };

    // Spawn background task to update search counter concurrently without blocking output
    tokio::task::spawn_blocking(|| {
        record_search();
    });

    let body = RequestBody {
        contents: vec![Content {
            parts: vec![Part {
                text: query_str.clone(),
            }],
        }],
        tools: vec![Tool {
            google_search: serde_json::json!({}),
        }],
        generation_config: GenerationConfig {
            temperature: 0.0,
            top_p: 1.0,
        },
    };

    let client = reqwest::Client::new();

    if args.stream {
        let stream_url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:streamGenerateContent?alt=sse&key={}",
            args.model, api_key
        );
        if let Err(e) = handle_stream(&client, &stream_url, &body).await {
            print_error_and_exit(e, args.compact);
        }
        return;
    }

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        args.model, api_key
    );

    let response = match client
        .post(&url)
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
    {
        Ok(res) => res,
        Err(e) => {
            print_error_and_exit(format!("HTTP request failed: {}", e), args.compact);
        }
    };

    let status = response.status();
    let res_json: serde_json::Value = match response.json().await {
        Ok(json) => json,
        Err(e) => {
            print_error_and_exit(
                format!("Failed to parse response JSON: {}", e),
                args.compact,
            );
        }
    };

    if !status.is_success() {
        let err_msg = res_json["error"]["message"]
            .as_str()
            .unwrap_or("API returned an error");
        print_error_and_exit(
            format!("API Error (status {}): {}", status, err_msg),
            args.compact,
        );
    }

    if args.raw {
        print_json(&res_json, args.compact);
        return;
    }

    let output = parse_search_response(&query_str, &res_json);
    print_json(&output, args.compact);
}
