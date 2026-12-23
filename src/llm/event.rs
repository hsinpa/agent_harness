/// Something that happened inside the harness, worth telling the outside world about.
///
/// The harness never prints. It emits these events, and whoever called `chat`
/// decides what to do with them (print them, log them, show them in a GUI...).
///
/// To add a new kind of output: add a variant here, emit it in `client.rs`,
/// then `cargo check` will point at every `match` that needs a new arm.
#[derive(Debug, Clone)]
pub enum AgentEvent {
    /// The model asked for a tool, and it is about to run.
    ToolStart { name: String, arguments: String },
    /// A tool finished; `output` is what will be sent back to the model.
    ToolEnd { name: String, output: String },
    /// The user stopped a guarded tool, so it did not run.
    ToolStopped { name: String },
    /// The model's thinking for one reply (only if the model thinks).
    Thinking(String),
    /// The model's final text answer for this turn.
    Reply(String),
    /// How many tokens the last request and its reply used.
    ContextUsed { tokens: u64 },
    /// The context window is full, so the history is about to be summarized.
    CompactStart,
    /// The history was replaced with this summary.
    Compacted { summary: String },
}
