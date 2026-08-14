# AGENTS.md - Development & AI Agent Guidelines for `search`

This repository contains **`search`**, a high-performance Rust CLI utility that executes grounded Google Search queries via the Gemini API (`gemini-3.7-flash` by default) with real-time streaming and inline source citations.

---

## Core Mandates & Verification Commands

When making modifications or adding features to this codebase, always run and verify the following commands before completing tasks:

```bash
# 1. Format code according to Rust standards (ensure zero formatting diffs)
cargo fmt --check

# 2. Run linter and ensure ZERO warnings across all targets and features
cargo clippy --all-targets --all-features -- -D warnings

# 3. Execute unit test suite
cargo test

# 4. Install optimized release binary to cargo bin
cargo install --path .
```

---

## Testing Guidelines

- **OFFLINE UNIT TESTS**:
  - Automated tests (`cargo test`) **MUST NEVER** invoke live Gemini API endpoints or make external network calls.
  - Tests verify response parsing, inline citation mapping `[1]`, `[2]`, compact JSON formatting, and statistics calculations offline using mock API structures.

---

## Architecture & Module Overview

1. **CLI Interface (`src/types.rs`)**:
   - Built using `clap` (derive feature with env support).
   - Handles `<QUERY>`, `-s` / `--stream`, `--compact`, `-m` / `--model`, `--api-key`, and `--raw` flags.

2. **Gemini API Integration (`src/api.rs`)**:
   - Manages HTTP REST & Server-Sent Events (SSE) streaming connections to `generativelanguage.googleapis.com`.
   - Formats requests with Google Search grounding tool enabled (`google_search`).
   - Extracts inline grounding metadata, source titles, and URLs.

3. **Stats & Token Usage (`src/stats.rs`)**:
   - Tracks prompt tokens, candidate tokens, and response latency.

4. **CLI Entry Point (`src/main.rs`)**:
   - Resolves API keys (`GEMINI_API_KEY`, `GOOGLE_API_KEY`, `--api-key`).
   - Orchestrates non-streaming JSON and live streaming output logic.

---

## Engineering Guidelines & Rules

- **Surgical Editing**: Use targeted replacements to preserve existing tests and structure.
- **Zero Linter Warnings**: Always pass `cargo clippy` cleanly.
- **Clean REST Integration**: Use pure `reqwest` and `serde_json` without heavy third-party AI wrappers.
