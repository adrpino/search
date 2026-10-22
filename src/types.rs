use clap::Parser;
use serde::{Deserialize, Serialize};

#[derive(Parser, Debug)]
#[command(
    name = "search",
    author,
    version,
    about = "High-performance CLI for real-time web-grounded Google Search queries via the Gemini API",
    after_help = "Examples:\n  search \"Latest Rust 2024 features\"            # Pretty-printed JSON with inline citations\n  search --compact \"Current price of Bitcoin\"    # Single-line compact JSON for scripts & LLMs\n  search -s \"Who won the last Champions League\"  # Stream live human-readable output to terminal\n  search -m gemini-3.1-pro \"Deep technical topic\" # Use a specific model\n  search --stats                                 # View total searches and estimated costs"
)]
pub struct Args {
    /// Search query string
    #[arg(required_unless_present = "stats")]
    pub query: Vec<String>,

    /// Gemini API Key (defaults to GEMINI_API_KEY or GOOGLE_API_KEY env var)
    #[arg(long, env = "GEMINI_API_KEY", hide_env_values = true)]
    pub api_key: Option<String>,

    /// Gemini Model ID
    #[arg(short, long, default_value = "gemini-3.7-flash")]
    pub model: String,

    /// Stream human-readable response directly to terminal in real-time
    #[arg(short, long, default_value_t = false)]
    pub stream: bool,

    /// Output compact single-line JSON instead of pretty-printed JSON
    #[arg(long, default_value_t = false)]
    pub compact: bool,

    /// Output raw unmodified response JSON from Gemini API
    #[arg(long, default_value_t = false)]
    pub raw: bool,

    /// Display search usage statistics and estimated costs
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_args_default_model_and_flags() {
        let args = Args::try_parse_from(["search", "Rust", "programming"]).unwrap();
        assert_eq!(
            args.query,
            vec!["Rust".to_string(), "programming".to_string()]
        );
        assert_eq!(args.model, "gemini-3.7-flash");
        assert!(!args.stream);
        assert!(!args.compact);
        assert!(!args.raw);
        assert!(!args.stats);
    }

    #[test]
    fn test_args_custom_model_and_compact() {
        let args =
            Args::try_parse_from(["search", "-m", "gemini-3.1-pro", "--compact", "query"]).unwrap();
        assert_eq!(args.model, "gemini-3.1-pro");
        assert!(args.compact);
    }

    #[test]
    fn test_args_stats_flag_without_query() {
        let args = Args::try_parse_from(["search", "--stats"]).unwrap();
        assert!(args.stats);
        assert!(args.query.is_empty());
    }

    #[test]
    fn test_args_stream_flag() {
        let args = Args::try_parse_from(["search", "-s", "live search"]).unwrap();
        assert!(args.stream);
    }
}
