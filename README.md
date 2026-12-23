# Harness

A small LLM agent harness written from scratch in Rust, to learn how one works under the hood.

> **Who made this:** the design is by a human. The code is written by [Claude Code](https://claude.com/claude-code).
>
> **Inspired by:** [Build a Coding Agent Harness From an Empty Loop](https://www.youtube.com/watch?v=hUCn9ZnXujQ),
> a talk by Tejas Kumar (IBM) on the AI Engineer channel.

This is an educational project, not a production tool. It uses no agent framework,
only `reqwest` for HTTP, `serde_json` for JSON, and a small macro crate of its own.

The LLM runs locally, on a [`llama-server`](https://github.com/ggml-org/llama.cpp) from
llama.cpp. The harness talks to it over HTTP at `localhost`, so no cloud API or API key is needed.

## How it works

### Two loops

The harness is one loop inside another:

```text
conversation loop (src/main.rs)
│  read the user's message, add it to memory
│
└─ tool loop (src/llm/client.rs)
   │  send the whole memory to the model
   ├─ model asks for tools → run them, save the results, send again
   └─ model replies with text → show it, go back to the user
```

- **The outer loop** is the conversation. Each round is one message from the user.
- **The inner loop** is what makes it an agent. The model can call tools as many
  times as it needs before it answers.

### Memory and cache

The model remembers nothing between requests, so the harness keeps the
conversation and sends all of it every time. The one exception is the model's
thinking, which is stored but not sent back.

Resending is slow if the server has to process everything again. A server with
prompt caching, such as `llama-server`, can reuse its work when a request starts
the same way as the last one. The harness keeps that start stable:

- The system prompt is built once and always goes first.
- During a conversation, new messages are only added to the end.

In Rust, each message sits behind an `Rc` (a shared pointer), so copying the
memory copies pointers, not the messages.

### Compact

The model can only see a limited number of tokens at once. `/compact` asks the
model to summarize the conversation, then replaces the history with that summary.
If the request fails, the history is left unchanged.

This also happens automatically when llama-server says the context is full: the
harness compacts, then sends the request again. If the history is too long even
to summarize, long messages are cut short in the copy sent for the summary.

The history is rewritten, so the cached work on the old messages is lost. In
return, every later request is shorter.

### Expandable tools

A tool is a normal Rust function with `#[tool]` on it:

```rust
/// Read part of a text file from disk. Returns at most 200 lines per call.
#[tool]
pub fn read(path: String, start_line: usize, max_lines: usize) -> String { ... }
```

The macro generates the rest. The function name becomes the tool name, the doc
comment becomes the description the model reads, and the parameters become the
JSON schema.

The harness comes with `list`, `read`, `write` and `shell` (runs a command in PowerShell on Windows, or `sh` on macOS and Linux). To add another tool:

1. Write the function in a new file in `src/llm/tools/`.
2. Declare and export it in `src/llm/tools/mod.rs`.
3. Add it to the list in `src/llm/tools/registry.rs`.

Parameters can only be `String` or `usize` for now. Other types need a `ToolParam` impl.

### Guardrail

Some tools can do damage, so the harness asks you before it runs them. For now
that is `write`, because it replaces the whole file, and `shell`, because a command can do anything.

| Your answer | What happens |
|---|---|
| Enter, `y` or `yes` | The tool runs |
| `n` or `no` | The tool is stopped |
| Any other text | The tool is stopped, and the model is told your reason |

When you stop a tool, the model gets a message saying so in place of the tool's
result, so it can change its plan.

To guard another tool, add its name to `GUARDED_TOOLS` in `src/llm/guardrail.rs`.

## Run it

You need a recent stable Rust (1.88 or newer) and a running
local `llama-server` with a model that supports tool calls.

1. Set `LLAMA_URL`, `MODEL` and `CONTEXT_SIZE` at the top of `src/main.rs` to match your server.
2. Start the chat:

```sh
cargo run
```

| Command | What it does |
|---|---|
| `/new` | Forget the conversation and start over |
| `/compact` | Replace the conversation with a summary |
| `exit` | Quit |
