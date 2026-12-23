//! Everything that appears on screen while the agent works is decided here.

use std::io::{self, Write};

use crate::CONTEXT_SIZE;
use crate::llm::{AgentEvent, Approval, ToolCall};

// ANSI escape codes: special text the terminal reads as "change color" instead of printing.
const LIGHT_BLUE: &str = "\x1b[94m";
const YELLOW: &str = "\x1b[93m";
const RESET: &str = "\x1b[0m";
/// Three codes in a row: erase the screen (2J), erase the scrollback (3J),
/// and move the cursor to the top-left corner (H).
const CLEAR_SCREEN: &str = "\x1b[2J\x1b[3J\x1b[H";

/// The first line the user sees, at startup and after `/new`.
pub fn print_welcome() {
    println!(
        "Chat with llama (type 'exit' to quit, '/new' to start over, '/compact' to shrink the history)"
    );
}

pub fn clear_screen() {
    print!("{CLEAR_SCREEN}");
    // No newline here, so `flush` makes sure the codes reach the terminal now.
    let _ = io::stdout().flush();
}

/// The listener: turns one harness event into console output.
pub fn print_event(event: &AgentEvent) {
    match event {
        AgentEvent::ToolStart { name, arguments } => {
            println!("{YELLOW}[tool] {name}({arguments}){RESET}");
        }
        AgentEvent::ToolEnd { name, .. } => {
            // Tool output can be a whole file, so we don't print it here.
            println!("{YELLOW}[tool done] {name}{RESET}");
        }
        AgentEvent::ToolStopped { name } => {
            println!("{YELLOW}[tool stopped] {name}{RESET}");
        }
        AgentEvent::Thinking(thinking) => {
            println!("{LIGHT_BLUE}Thinking: {thinking}{RESET}");
        }
        AgentEvent::Reply(reply) => {
            println!("Model: {reply}");
        }
        AgentEvent::ContextUsed { tokens } => {
            println!("{YELLOW}[context] {tokens} / {CONTEXT_SIZE} tokens{RESET}");
        }
        AgentEvent::CompactStart => {
            println!("{YELLOW}[context full] Compacting the conversation...{RESET}");
        }
        AgentEvent::Compacted { summary } => print_compacted(summary),
    }
}

/// Show the summary that replaced the conversation, so the user can see what was kept.
pub fn print_compacted(summary: &str) {
    println!("{YELLOW}[compacted] The conversation is now this summary:{RESET}\n{summary}");
}

/// Ask the user whether a guarded tool may run, and wait for the answer.
pub fn ask_approval(call: &ToolCall) -> Approval {
    println!(
        "{YELLOW}[guardrail] {}({}){RESET}",
        call.name, call.arguments
    );
    print!("{YELLOW}Enter or y = run, n = stop, or type a reason to stop: {RESET}");
    // If flush fails we can still read the answer, so ignore the error.
    let _ = io::stdout().flush();

    let mut answer = String::new();
    match io::stdin().read_line(&mut answer) {
        // 0 bytes means the input was closed. A real Enter still gives us "\n".
        // If we can't get an answer, the safe choice is to stop.
        Ok(0) | Err(_) => Approval::Stopped { reason: None },
        Ok(_) => Approval::from_answer(&answer),
    }
}
