# AGENTS.md

Guidance for any AI coding agent working in this repository.

## What this repo is

An **educational** project: building an LLM agent harness from scratch in Rust,
so the owner can understand how a harness works under the hood (the chat loop,
message history, tool calls, and so on).

The owner is still learning Rust. The goal is understanding, not shipping
features fast.

## Rules for agents

1. **Do only what was asked.** Do not add features, refactors, abstractions,
   error-handling layers, tests, or dependencies beyond the request. If you
   think something more is needed, suggest it in your reply and let the owner
   decide.
2. **Go step by step.** Prefer small, incremental changes the owner can read
   and run. One concept per step is ideal.
3. **Teach while you code.** Explain the Rust involved in plain language
   (ownership, borrowing, `Result` and `?`, traits, lifetimes, etc.) when it
   first appears. Be patient; assume the owner is new to Rust.
4. **Explain the "why" of the harness.** When adding a piece of the agent
   harness, say what role it plays (for example: "this keeps the conversation
   history so the model sees earlier turns").
5. **Keep dependencies minimal.** Currently `reqwest` (HTTP) and `serde_json`
   (JSON), plus `syn` and `quote` in the macro crate. Ask before adding another
   crate.

## Project layout

- `src/main.rs` — the conversation loop: reads user input, handles `/new`,
  `/compact` and `exit`, and passes messages to the client.
- `src/console.rs` — terminal output and the approval prompt.
- `src/llm/client.rs` — the tool loop: sends requests and runs the tools the
  model asks for.
- `src/llm/api.rs` — converts between our types and the chat API's JSON.
- `src/llm/memory.rs` — the conversation history.
- `src/llm/system_prompt.rs` — builds the system prompt.
- `src/llm/compact/` — replaces the history with a summary.
- `src/llm/guardrail.rs` — which tools need the user's approval.
- `src/llm/event.rs` — events the client reports to the console.
- `src/llm/tools/` — the tools, the `Tool` trait, and the registry.
- `harness-macros/` — the `#[tool]` macro crate.
- `Cargo.toml` — package manifest, workspace, and dependencies.

## Commands

```sh
cargo build    # compile
cargo run      # run the chat loop (needs a running llama-server)
cargo check    # fast type-check without building a binary
cargo fmt      # format code
cargo clippy   # lint
```

Run `cargo check` (or `cargo build`) after changing code to make sure it
compiles before handing back to the owner.
