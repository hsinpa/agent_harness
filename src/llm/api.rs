//! The JSON format of the OpenAI-compatible chat API.
//!
//! This is the only file that knows what the server's JSON looks like.
//! It turns our Rust types into request JSON, and response JSON back into
//! Rust types, so the rest of the harness never digs through raw JSON.

use serde_json::{Value, json};

use super::{LLMMemory, MessageSlot, Role, ToolCall};

/// One reply from the model, pulled out of the response JSON.
pub struct ModelReply {
    /// The model's thinking, if it sent any.
    pub thinking: Option<String>,
    /// The text answer. `None` if the server sent no text.
    pub content: Option<String>,
    /// Tools the model wants to run. Empty if it answered directly.
    pub tool_calls: Vec<ToolCall>,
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

    json!({
        "model": model,
        "messages": messages,
        "tools": tool_schemas
    })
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
    }
}

/// Copy one tool call out of the JSON into our own `ToolCall` struct.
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
