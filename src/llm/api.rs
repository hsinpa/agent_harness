//! The JSON format of the OpenAI-compatible chat API.
//!
//! Turns our Rust types into request JSON, and response JSON back into Rust types.

use std::error::Error;
use std::fmt;

use serde_json::{Value, json};

use super::{LLMMemory, MessageSlot, Role, ToolCall};

/// The error for "the conversation no longer fits in the model's context window".
/// It has its own type so callers can tell it apart from other errors and react to it.
#[derive(Debug)]
pub struct ContextFull;

/// The text shown when this error is printed with `{e}`.
impl fmt::Display for ContextFull {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "the conversation does not fit in the model's context window")
    }
}

/// Marks the type as an error, so it can travel inside a `Box<dyn Error>`.
impl Error for ContextFull {}

/// Does this error response from llama-server mean the context window is full?
pub fn is_context_full(error_body: &str) -> bool {
    error_body.contains("exceed_context_size_error")
}

/// One reply from the model, pulled out of the response JSON.
pub struct ModelReply {
    /// The model's thinking, if it sent any.
    pub thinking: Option<String>,
    /// The text answer. `None` if the server sent no text.
    pub content: Option<String>,
    /// Tools the model wants to run. Empty if it answered directly.
    pub tool_calls: Vec<ToolCall>,
    /// Tokens used by this request plus its reply. `None` if the server didn't say.
    pub total_tokens: Option<u64>,
    /// True if the model ran out of room before it finished writing.
    pub cut_off: bool,
}

/// Build the JSON body for one request: model, system prompt, whole conversation, and tools.
pub fn request_body(
    model: &str,
    system_prompt: &str,
    memory: &LLMMemory,
    tool_schemas: Vec<Value>,
) -> Value {
    // The system prompt always goes first, then the conversation after it.
    let mut messages = vec![json!({ "role": Role::System.as_str(), "content": system_prompt })];
    messages.extend(memory.all().iter().map(|slot| slot_to_json(slot)));

    let mut body = json!({ "model": model, "messages": messages });

    // Leave the field out when there are no tools: some servers reject an empty list.
    if !tool_schemas.is_empty() {
        body["tools"] = json!(tool_schemas);
    }

    body
}

/// Pull the model's reply out of the response JSON.
pub fn parse_reply(response: &Value) -> ModelReply {
    let message = &response["choices"][0]["message"];

    // `as_array()` gives `Option<&Vec<Value>>`. If the field is missing,
    // `map_or` falls back to an empty list.
    let tool_calls = message["tool_calls"]
        .as_array()
        .map_or(Vec::new(), |calls| {
            calls.iter().map(parse_tool_call).collect()
        });

    ModelReply {
        // llama-server puts the model's thinking in its own field.
        thinking: text_field(&message["reasoning_content"]),
        content: text_field(&message["content"]),
        tool_calls,
        // `usage` sits at the top of the response, next to `choices`.
        total_tokens: response["usage"]["total_tokens"].as_u64(),
        cut_off: response["choices"][0]["finish_reason"] == "length",
    }
}

fn parse_tool_call(call: &Value) -> ToolCall {
    ToolCall {
        id: text_field(&call["id"]).unwrap_or_default(),
        name: text_field(&call["function"]["name"]).unwrap_or_default(),
        arguments: text_field(&call["function"]["arguments"]).unwrap_or("{}".to_string()),
    }
}

/// A JSON string field as an owned `String`, or `None` if it's missing or not a string.
fn text_field(value: &Value) -> Option<String> {
    value.as_str().map(|s| s.to_string())
}

/// Turn one stored message into the JSON shape the API expects.
fn slot_to_json(slot: &MessageSlot) -> Value {
    let mut json = json!({ "role": slot.role().as_str(), "content": slot.content() });

    // An assistant message that asked for tools carries the calls.
    if !slot.tool_calls().is_empty() {
        let calls: Vec<Value> = slot
            .tool_calls()
            .iter()
            .map(|call| {
                json!({
                    "id": call.id,
                    "type": "function",
                    "function": { "name": call.name, "arguments": call.arguments }
                })
            })
            .collect();
        json["tool_calls"] = json!(calls);
    }

    // A tool result says which call it answers.
    if let Some(id) = slot.tool_call_id() {
        json["tool_call_id"] = json!(id);
    }

    json
}
