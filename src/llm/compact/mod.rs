//! Compaction: replace a long conversation with a short summary of it.
//!
//! The model only knows what we send it, and we resend the whole history every time.
//! When the history gets too long for the context window, we ask the model to
//! summarize it, then continue from the summary instead of the full history.

use std::error::Error;

use super::api::ContextFull;
use super::{LLMMemory, LlmClient, MessageSlot, Role};

/// The instruction added after the conversation to ask for a summary.
const COMPACT_PROMPT: &str = "\
Summarize our conversation so far. Your summary will replace the conversation, \
so include everything needed to continue the work:
- what the user wants, with their latest request word for word if it is not done yet
- decisions made and important facts learned
- files read or changed, and what matters in them
- what is still left to do
Reply with the summary only. Do not continue the task.";

/// Put in front of the summary, so the model knows what it is looking at.
const SUMMARY_HEADER: &str = "Summary of our conversation so far:";

/// If the history is too long even to summarize, cut each message to this many characters.
/// If that is still too long, halve it and try again, down to `MIN_CHARS`.
const FIRST_CHARS: usize = 4000;
const MIN_CHARS: usize = 250;

/// Replace everything in `memory` with a summary written by the model.
/// Returns the summary, so the caller can show it.
/// If anything fails, `memory` is left unchanged.
pub fn compact(client: &LlmClient, memory: &mut LLMMemory) -> Result<String, Box<dyn Error>> {
    if memory.all().is_empty() {
        return Err("there is no conversation to compact yet".into());
    }

    // Try the full history first, then shorter and shorter copies until one fits.
    let mut request = memory.clone();
    let mut max_chars = FIRST_CHARS;
    let summary = loop {
        match ask_for_summary(client, request) {
            Err(e) if e.is::<ContextFull>() && max_chars >= MIN_CHARS => {
                request = memory.shortened(max_chars);
                max_chars /= 2;
            }
            // Success, or an error that shortening can't fix. `?` returns the error.
            result => break result?,
        }
    };

    // Only now, with the summary in hand, is it safe to drop the old messages.
    memory.clear();
    memory.push(MessageSlot::new(
        Role::User,
        format!("{SUMMARY_HEADER}\n\n{summary}"),
    ));

    Ok(summary)
}

/// Send the history plus our instruction, and get the summary back.
/// `history` is a copy, so the instruction never ends up in the real history.
fn ask_for_summary(client: &LlmClient, mut history: LLMMemory) -> Result<String, Box<dyn Error>> {
    history.push(MessageSlot::new(Role::User, COMPACT_PROMPT.to_string()));

    // No tools (an empty list): we want a summary, not another tool call.
    let reply = client.send(&history, Vec::new())?;

    // The history fit, but left too little room to write the whole summary.
    if reply.cut_off {
        return Err(ContextFull.into());
    }

    let summary = reply.content.unwrap_or_default().trim().to_string();
    if summary.is_empty() {
        return Err("the model sent no summary".into());
    }
    Ok(summary)
}
