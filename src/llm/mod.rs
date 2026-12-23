//! Everything about talking to the language model lives in this module.

mod api;
mod client;
mod event;
mod guardrail;
mod memory;
mod system_prompt;
pub mod tools;

pub use client::LlmClient;
pub use event::AgentEvent;
pub use guardrail::Approval;
pub use memory::{LLMMemory, MessageSlot, Role, ToolCall};

