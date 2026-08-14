use clap::Parser;
use serde::{Deserialize, Serialize};

#[derive(Parser, Debug)]
#[command(
    name = "search",
    author,
    version,
    about = "Grounded Google Search CLI using Gemini API"
)]
pub struct Args {
    /// Search query
    #[arg(required_unless_present = "stats")]
    pub query: Vec<String>,

    /// Gemini API Key (defaults to GEMINI_API_KEY or GOOGLE_API_KEY env var)
    #[arg(long, env = "GEMINI_API_KEY")]
    pub api_key: Option<String>,

    /// Gemini Model ID
    #[arg(short, long, default_value = "gemini-3.6-flash")]
    pub model: String,

    /// Stream human-readable response directly to terminal in real-time
    #[arg(short, long, default_value_t = false)]
    pub stream: bool,

    /// Output compact JSON instead of pretty-printed JSON
    #[arg(long, default_value_t = false)]
    pub compact: bool,

    /// Output raw response from Gemini API
    #[arg(long, default_value_t = false)]
    pub raw: bool,

    /// Display search usage statistics
    #[arg(long, default_value_t = false)]
    pub stats: bool,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchSource {
    pub index: usize,
    pub title: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct UsageMetadata {
    pub prompt_tokens: u64,
    pub candidates_tokens: u64,
    pub thoughts_tokens: u64,
    pub total_tokens: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SearchOutput {
    pub query: String,
    pub answer: String,
    pub sources: Vec<SearchSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_metadata: Option<UsageMetadata>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ErrorOutput {
    pub error: String,
}

#[derive(Serialize)]
pub struct GenerationConfig {
    pub temperature: f32,
    #[serde(rename = "topP")]
    pub top_p: f32,
}

#[derive(Serialize)]
pub struct RequestBody {
    pub contents: Vec<Content>,
    pub tools: Vec<Tool>,
    #[serde(rename = "generationConfig")]
    pub generation_config: GenerationConfig,
}

#[derive(Serialize)]
pub struct Content {
    pub parts: Vec<Part>,
}

#[derive(Serialize)]
pub struct Part {
    pub text: String,
}

#[derive(Serialize)]
pub struct Tool {
    #[serde(rename = "googleSearch")]
    pub google_search: serde_json::Value,
}
