mod api;
mod stats;
mod types;

use api::{handle_stream, insert_citations, print_error_and_exit, print_json};
use clap::Parser;
use stats::{load_stats, record_search};
use std::env;
use types::{
    Args, Content, GenerationConfig, Part, RequestBody, SearchOutput, SearchSource, Tool,
    UsageMetadata,
};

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

    let candidate = &res_json["candidates"][0];
    let raw_answer = candidate["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let grounding_meta = &candidate["groundingMetadata"];

    let mut sources = Vec::new();
    if let Some(chunks) = grounding_meta["groundingChunks"].as_array() {
        for (i, chunk) in chunks.iter().enumerate() {
            let title = chunk["web"]["title"]
                .as_str()
                .unwrap_or("Untitled")
                .to_string();
            let url = chunk["web"]["uri"].as_str().unwrap_or("").to_string();
            sources.push(SearchSource {
                index: i + 1,
                title,
                url,
            });
        }
    }

    let answer = if let Some(supports) = grounding_meta["groundingSupports"].as_array() {
        insert_citations(&raw_answer, supports)
    } else {
        raw_answer
    };

    let usage = res_json.get("usageMetadata").map(|u| UsageMetadata {
        prompt_tokens: u["promptTokenCount"].as_u64().unwrap_or(0),
        candidates_tokens: u["candidatesTokenCount"].as_u64().unwrap_or(0),
        thoughts_tokens: u["thoughtsTokenCount"].as_u64().unwrap_or(0),
        total_tokens: u["totalTokenCount"].as_u64().unwrap_or(0),
    });

    let output = SearchOutput {
        query: query_str,
        answer,
        sources,
        usage_metadata: usage,
    };

    print_json(&output, args.compact);
}
