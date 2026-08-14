use crate::types::{ErrorOutput, RequestBody, SearchOutput, SearchSource, UsageMetadata};
use futures_util::StreamExt;
use serde::Serialize;
use std::io::{self, Write};
use std::process::exit;

pub fn parse_search_response(query: &str, res_json: &serde_json::Value) -> SearchOutput {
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

    SearchOutput {
        query: query.to_string(),
        answer,
        sources,
        usage_metadata: usage,
    }
}

pub fn insert_citations(text: &str, supports: &[serde_json::Value]) -> String {
    struct Insertion {
        index: usize,
        marker: String,
    }
    let mut insertions = Vec::new();

    for support in supports {
        if let (Some(end_index), Some(chunk_indices)) = (
            support["segment"]["endIndex"].as_u64(),
            support["groundingChunkIndices"].as_array(),
        ) {
            let marker = chunk_indices
                .iter()
                .filter_map(|idx| idx.as_u64())
                .map(|idx| format!("[{}]", idx + 1))
                .collect::<Vec<_>>()
                .join("");

            if !marker.is_empty() {
                insertions.push(Insertion {
                    index: end_index as usize,
                    marker,
                });
            }
        }
    }

    if insertions.is_empty() {
        return text.to_string();
    }

    // Sort insertions descending by index
    insertions.sort_by(|a, b| b.index.cmp(&a.index));

    let mut result_bytes = text.as_bytes().to_vec();

    for ins in insertions {
        let pos = ins.index.min(result_bytes.len());
        let mut valid_pos = pos;
        while valid_pos > 0 && !text.is_char_boundary(valid_pos) {
            valid_pos -= 1;
        }
        let marker_bytes = ins.marker.as_bytes();
        result_bytes.splice(valid_pos..valid_pos, marker_bytes.iter().cloned());
    }

    String::from_utf8_lossy(&result_bytes).to_string()
}

pub fn print_json<T: Serialize>(value: &T, compact: bool) {
    let output = if compact {
        serde_json::to_string(value)
    } else {
        serde_json::to_string_pretty(value)
    };

    match output {
        Ok(json_str) => println!("{}", json_str),
        Err(e) => eprintln!("Error serializing output JSON: {}", e),
    }
}

pub fn print_error_and_exit(message: impl Into<String>, compact: bool) -> ! {
    let err = ErrorOutput {
        error: message.into(),
    };
    print_json(&err, compact);
    exit(1);
}

pub async fn handle_stream(
    client: &reqwest::Client,
    url: &str,
    body: &RequestBody,
) -> Result<(), String> {
    let response = client
        .post(url)
        .header("Content-Type", "application/json")
        .json(body)
        .send()
        .await
        .map_err(|e| format!("HTTP request failed: {}", e))?;

    if !response.status().is_success() {
        let text = response.text().await.unwrap_or_default();
        return Err(format!("Stream request failed: {}", text));
    }

    let mut stream = response.bytes_stream();
    let mut buffer = String::new();
    let mut grounding_meta: Option<serde_json::Value> = None;
    let mut usage_meta: Option<serde_json::Value> = None;

    while let Some(chunk_result) = stream.next().await {
        let bytes = chunk_result.map_err(|e| format!("Stream error: {}", e))?;
        let text = String::from_utf8_lossy(&bytes);
        buffer.push_str(&text);

        while let Some(line_end) = buffer.find('\n') {
            let line = buffer[..line_end].trim().to_string();
            buffer.drain(..=line_end);

            if let Some(json_str) = line.strip_prefix("data: ") {
                if json_str == "[DONE]" {
                    continue;
                }
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) {
                    if let Some(candidate) = val["candidates"].get(0) {
                        if let Some(text_chunk) = candidate["content"]["parts"][0]["text"].as_str()
                        {
                            print!("{}", text_chunk);
                            let _ = io::stdout().flush();
                        }
                        if candidate.get("groundingMetadata").is_some() {
                            grounding_meta = Some(candidate["groundingMetadata"].clone());
                        }
                    }
                    if val.get("usageMetadata").is_some() {
                        usage_meta = Some(val["usageMetadata"].clone());
                    }
                }
            }
        }
    }

    println!("\n");

    if let Some(chunks) = grounding_meta
        .as_ref()
        .and_then(|meta| meta["groundingChunks"].as_array())
        .filter(|chunks| !chunks.is_empty())
    {
        println!("--- Sources ---");
        for (i, chunk) in chunks.iter().enumerate() {
            let title = chunk["web"]["title"].as_str().unwrap_or("Untitled");
            let url = chunk["web"]["uri"].as_str().unwrap_or("");
            println!("[{}] {} ({})", i + 1, title, url);
        }
    }

    if let Some(u) = usage_meta {
        let total = u["totalTokenCount"].as_u64().unwrap_or(0);
        if total > 0 {
            println!("\n[Tokens used: {}]", total);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_citations() {
        let text = "Hello world.";
        let supports = serde_json::json!([
            {
                "segment": { "endIndex": 11 },
                "groundingChunkIndices": [0]
            }
        ]);
        let result = insert_citations(text, supports.as_array().unwrap());
        assert_eq!(result, "Hello world[1].");
    }

    #[test]
    fn test_insert_citations_multiple_sources() {
        let text = "First claim and second claim.";
        let supports = serde_json::json!([
            {
                "segment": { "endIndex": 11 },
                "groundingChunkIndices": [0, 1]
            },
            {
                "segment": { "endIndex": 28 },
                "groundingChunkIndices": [2]
            }
        ]);
        let result = insert_citations(text, supports.as_array().unwrap());
        assert_eq!(result, "First claim[1][2] and second claim[3].");
    }

    #[test]
    fn test_insert_citations_empty_supports() {
        let text = "Unreferenced text.";
        let supports = serde_json::json!([]);
        let result = insert_citations(text, supports.as_array().unwrap());
        assert_eq!(result, "Unreferenced text.");
    }

    #[test]
    fn test_insert_citations_utf8_multibyte() {
        let text = "España y Japón tienen tecnología.";
        let byte_len_first = "España y Japón".len();
        let supports = serde_json::json!([
            {
                "segment": { "endIndex": byte_len_first },
                "groundingChunkIndices": [0]
            }
        ]);
        let result = insert_citations(text, supports.as_array().unwrap());
        assert_eq!(result, "España y Japón[1] tienen tecnología.");
    }

    #[test]
    fn test_insert_citations_out_of_bounds() {
        let text = "Short";
        let supports = serde_json::json!([
            {
                "segment": { "endIndex": 999 },
                "groundingChunkIndices": [0]
            }
        ]);
        let result = insert_citations(text, supports.as_array().unwrap());
        assert_eq!(result, "Short[1]");
    }

    #[test]
    fn test_parse_search_response_full_structure() {
        let sample_response = serde_json::json!({
            "candidates": [
                {
                    "content": {
                        "parts": [
                            { "text": "Rust is blazing fast." }
                        ]
                    },
                    "groundingMetadata": {
                        "groundingChunks": [
                            {
                                "web": {
                                    "title": "Rust Lang",
                                    "uri": "https://www.rust-lang.org"
                                }
                            }
                        ],
                        "groundingSupports": [
                            {
                                "segment": { "endIndex": 20 },
                                "groundingChunkIndices": [0]
                            }
                        ]
                    }
                }
            ],
            "usageMetadata": {
                "promptTokenCount": 25,
                "candidatesTokenCount": 15,
                "thoughtsTokenCount": 0,
                "totalTokenCount": 40
            }
        });

        let output = parse_search_response("Rust speed", &sample_response);
        assert_eq!(output.query, "Rust speed");
        assert_eq!(output.answer, "Rust is blazing fast[1].");
        assert_eq!(output.sources.len(), 1);
        assert_eq!(output.sources[0].title, "Rust Lang");
        assert_eq!(output.sources[0].url, "https://www.rust-lang.org");
        assert!(output.usage_metadata.is_some());
        let usage = output.usage_metadata.unwrap();
        assert_eq!(usage.total_tokens, 40);
        assert_eq!(usage.prompt_tokens, 25);
    }
}
