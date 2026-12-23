use std::error::Error;

use serde_json::Value;

use super::api::{self, ContextFull, ModelReply};
use super::compact::compact;
use super::guardrail;
use super::system_prompt;
use super::tools::ToolRegistry;
use super::{AgentEvent, Approval, LLMMemory, MessageSlot, Role, ToolCall};

/// How many times one `chat` call may compact. Without a limit, a file too big for the
/// context could loop forever: read it, compact, read it again...
const MAX_COMPACTS: u32 = 3;

/// Sent after an automatic compact, so the model carries on instead of waiting for the user.
const CONTINUE_PROMPT: &str = "Continue from the summary: do what is still left to do.";

/// Talks to an OpenAI-compatible chat endpoint (here: llama.cpp's `llama-server`).
pub struct LlmClient {
    url: String,
    model: String,
    /// Standing instructions, sent at the start of every request.
    system_prompt: String,
    http: reqwest::blocking::Client,
    tools: ToolRegistry,
}

impl LlmClient {
    pub fn new(url: &str, model: &str) -> Self {
        LlmClient {
            url: url.to_string(),
            model: model.to_string(),
            // Built once, so the text stays the same and the server can reuse its cached work on it.
            system_prompt: system_prompt::build(),
            // By default reqwest gives up after 30 seconds, but a local model can need longer,
            // especially to write a summary. `None` means: wait as long as it takes.
            http: reqwest::blocking::Client::builder()
                .timeout(None)
                .build()
                .expect("Failed to build the HTTP client"),
            tools: ToolRegistry::new(),
        }
    }

    /// Send the conversation to the model, running tools until it replies with text.
    /// Every message is saved into `memory`; progress is reported through `on_event`.
    /// If the context window is full, the history is compacted and the request sent again.
    /// `approve` is asked before each guarded tool runs.
    pub fn chat(
        &self,
        memory: &mut LLMMemory,
        on_event: &dyn Fn(&AgentEvent),
        approve: &dyn Fn(&ToolCall) -> Approval,
    ) -> Result<(), Box<dyn Error>> {
        let mut compacts = 0;

        loop {
            let reply = match self.send(memory, self.tools.schemas()) {
                Ok(reply) => reply,
                // `is::<ContextFull>()` asks which concrete error is inside the `Box<dyn Error>`.
                Err(e) if e.is::<ContextFull>() && compacts < MAX_COMPACTS => {
                    compacts += 1;
                    on_event(&AgentEvent::CompactStart);
                    let summary = compact(self, memory)?;
                    memory.push(MessageSlot::new(Role::User, CONTINUE_PROMPT.to_string()));
                    on_event(&AgentEvent::Compacted { summary });
                    continue; // ask again, now with the short history
                }
                Err(e) => return Err(e),
            };

            // Report after every round: tool results make the context grow within one turn.
            if let Some(tokens) = reply.total_tokens {
                on_event(&AgentEvent::ContextUsed { tokens });
            }

            // The model may think before a tool call too, so report it every round.
            if let Some(thinking) = &reply.thinking {
                on_event(&AgentEvent::Thinking(thinking.clone()));
            }

            if !reply.tool_calls.is_empty() {
                self.run_tools(reply, memory, on_event, approve);
                continue; // ask again, now with the tool results in memory
            }

            let text = reply.content.ok_or("model sent no text")?;
            on_event(&AgentEvent::Reply(text.clone()));
            memory.push(MessageSlot::new(Role::Assistant, text).with_thinking(reply.thinking));
            return Ok(());
        }
    }

    /// One round trip: send the conversation, get back the model's reply.
    /// `tool_schemas` are the tools the model may ask for; empty means none.
    /// `pub(super)`: only code inside the `llm` module can call this.
    pub(super) fn send(
        &self,
        memory: &LLMMemory,
        tool_schemas: Vec<Value>,
    ) -> Result<ModelReply, Box<dyn Error>> {
        let body = api::request_body(&self.model, &self.system_prompt, memory, tool_schemas);

        let response = self.http.post(&self.url).json(&body).send()?;

        // On failure, the body says what went wrong, so read it before giving up.
        let status = response.status();
        if !status.is_success() {
            let error_body = response.text()?;
            if api::is_context_full(&error_body) {
                return Err(ContextFull.into());
            }
            return Err(format!("{status}: {error_body}").into());
        }

        let json: Value = response.json()?;
        Ok(api::parse_reply(&json))
    }

    /// Run every tool the model asked for, and save the request and results into memory.
    /// A guarded tool runs only if the user approves; if not, its result says it was stopped.
    fn run_tools(
        &self,
        reply: ModelReply,
        memory: &mut LLMMemory,
        on_event: &dyn Fn(&AgentEvent),
        approve: &dyn Fn(&ToolCall) -> Approval,
    ) {
        // Run the tools first, while we can still borrow `reply.tool_calls`...
        let results: Vec<MessageSlot> = reply
            .tool_calls
            .iter()
            .map(|call| {
                // The guardrail. `&&` only calls `approve` if the tool is guarded.
                if guardrail::needs_approval(&call.name)
                    && let Approval::Stopped { reason } = approve(call)
                {
                    on_event(&AgentEvent::ToolStopped {
                        name: call.name.clone(),
                    });
                    // Every tool call needs a result, so the stop message takes its place.
                    // `return` leaves only this closure: the next tool call still gets its turn.
                    let message = guardrail::stop_message(reason.as_deref());
                    return MessageSlot::tool_result(call.id.clone(), message);
                }

                on_event(&AgentEvent::ToolStart {
                    name: call.name.clone(),
                    arguments: call.arguments.clone(),
                });
                let output = self.tools.run(&call.name, &call.arguments);
                on_event(&AgentEvent::ToolEnd {
                    name: call.name.clone(),
                    output: output.clone(),
                });
                MessageSlot::tool_result(call.id.clone(), output)
            })
            .collect();

        // Save the request before its results: the API expects that order.
        memory.push(
            MessageSlot::new(Role::Assistant, reply.content.unwrap_or_default())
                .with_thinking(reply.thinking)
                .with_tool_calls(reply.tool_calls),
        );

        for result in results {
            memory.push(result);
        }
    }
}
