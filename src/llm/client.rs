use std::error::Error;

use serde_json::Value;

use super::api::{self, ModelReply};
use super::guardrail;
use super::system_prompt;
use super::tools::ToolRegistry;
use super::{AgentEvent, Approval, LLMMemory, MessageSlot, Role, ToolCall};

/// Talks to an OpenAI-compatible chat endpoint (here: llama.cpp's `llama-server`).
pub struct LlmClient {
    /// Full URL of the chat endpoint, e.g. `http://localhost:9931/v1/chat/completions`.
    url: String,
    /// Model name. The server runs in router mode, so every request must name one.
    model: String,
    /// Standing instructions, sent at the start of every request.
    system_prompt: String,
    /// The HTTP client, created once and reused for every request.
    http: reqwest::blocking::Client,
    /// The tools the model is allowed to call.
    tools: ToolRegistry,
}

impl LlmClient {
    /// Build a new client for the given endpoint and model.
    pub fn new(url: &str, model: &str) -> Self {
        LlmClient {
            url: url.to_string(),
            model: model.to_string(),
            // Built once, so the text stays the same and the server can reuse its cached work on it.
            system_prompt: system_prompt::build(),
            http: reqwest::blocking::Client::new(),
            tools: ToolRegistry::new(),
        }
    }

    /// Send the whole conversation so far to the model.
    /// If the model asks for tools, run them and ask again, until it replies with text.
    /// Everything (tool calls, tool results, the final reply) is saved into `memory`.
    /// Progress (thinking, tool calls, the reply) is reported through `on_event`
    /// as it happens, so the caller decides how to show it.
    /// Before a guarded tool runs, `approve` is called to ask the user for a decision.
    pub fn chat(
        &self,
        memory: &mut LLMMemory,
        on_event: &dyn Fn(&AgentEvent),
        approve: &dyn Fn(&ToolCall) -> Approval,
    ) -> Result<(), Box<dyn Error>> {
        loop {
            let reply = self.send(memory)?;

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
    fn send(&self, memory: &LLMMemory) -> Result<ModelReply, Box<dyn Error>> {
        let body = api::request_body(&self.model, &self.system_prompt, memory, self.tools.schemas());

        let response: Value = self
            .http
            .post(&self.url)
            .json(&body)
            .send()?
            .error_for_status()?
            .json()?;

        Ok(api::parse_reply(&response))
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

        // Record the order to execute tool to memory
        memory.push(
            MessageSlot::new(Role::Assistant, reply.content.unwrap_or_default())
                .with_thinking(reply.thinking)
                .with_tool_calls(reply.tool_calls),
        );

        // Record the result from tools call
        for result in results {
            memory.push(result);
        }
    }
}
