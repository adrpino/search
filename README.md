# search

`search` is a high-performance CLI utility written in Rust that executes grounded Google Search queries via the Gemini API (`gemini-3.7-flash` by default).

It provides real-time web-grounded AI search results complete with inline citation markers, source metadata (titles and URLs), and structured JSON or live streaming output options.

---

## Features

- **Google Search Grounding:** Leverages Gemini's Google Search tool integration to return factual, web-grounded responses.
- **Inline Citations & Sources:** Automatically maps grounding references to inline citations `[1]`, `[2]` and lists source titles with URLs.
- **Structured JSON Output:** Returns clean, structured JSON containing the `query`, `answer`, `sources`, and `usage_metadata`.
- **Real-time Streaming:** Option (`-s` / `--stream`) to stream responses live to standard output with source references appended.
- **Compact & Raw Modes:** Supports single-line compact JSON (`--compact`) for shell pipeline integration (`jq`) or inspection of the raw API response (`--raw`).
- **Flexible Authentication:** Reads API keys from `GEMINI_API_KEY`, `GOOGLE_API_KEY`, or via `--api-key`.

---

## Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/) (Cargo 2024 edition or later)

### Build & Install

```bash
# Build release binary
cargo build --release

# Install locally
cargo install --path .
```

---

## Usage

### Environment Setup

Set your Gemini or Google API key as an environment variable:

```bash
export GEMINI_API_KEY="your-api-key-here"
# or
export GOOGLE_API_KEY="your-api-key-here"
```

### Basic Search

By default, `search` prints pretty-printed JSON containing the query answer and sources:

```bash
search "What are the latest features in Rust?"
```

### Options & Flags

| Flag / Option | Description |
| :--- | :--- |
| `<QUERY>` | The search query string (required). |
| `-s`, `--stream` | Stream human-readable response in real-time to standard output. |
| `--compact` | Output single-line compact JSON instead of pretty-printed JSON. |
| `-m`, `--model <MODEL>` | Gemini model ID (default: `gemini-3.7-flash`). |
| `--api-key <KEY>` | Gemini API Key (overrides env vars). |
| `--raw` | Print the unmodified raw JSON response from the Gemini API. |
| `--stats` | Display search usage statistics and estimated costs. |

### Examples

#### Streamed Live Output
```bash
search -s "Current weather in Tokyo"
```

#### Compact JSON Output (useful for CLI tools and scripts)
```bash
search --compact "Rust async trait status"
```

#### Custom Model Selection
```bash
search -m gemini-3.1-pro "Explain quantum key distribution"
```

---

## Output Format

Example JSON output structure:

```json
{
  "query": "Rust latest release features",
  "answer": "Rust 1.85 included lazy evaluation improvements [1] and new std library APIs [2].",
  "sources": [
    {
      "index": 1,
      "title": "Rust Blog",
      "url": "https://blog.rust-lang.org"
    },
    {
      "index": 2,
      "title": "Rust Release Notes",
      "url": "https://github.com/rust-lang/rust"
    }
  ],
  "usage_metadata": {
    "prompt_tokens": 42,
    "candidates_tokens": 128,
    "thoughts_tokens": 0,
    "total_tokens": 170
  }
}
```

---

## License

Distributed under the MIT License.
