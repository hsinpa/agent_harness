//! Everything that appears on screen while the agent works is decided here.

use std::io::{self, Write};

use crate::llm::{AgentEvent, Approval, ToolCall};

/// ANSI escape codes: special text the terminal reads as "change color" instead of printing.
const LIGHT_BLUE: &str = "\x1b[94m";
const YELLOW: &str = "\x1b[93m";
const RESET: &str = "\x1b[0m";

/// The listener: turns one harness event into console output.
pub fn print_event(event: &AgentEvent) {
    match event {
        AgentEvent::ToolStart { name, arguments } => {
            println!("{YELLOW}[tool] {name}({arguments}){RESET}");
        }
        AgentEvent::ToolEnd { name, output } => {
            // Tool output can be a whole file, so show only its size here.
            println!("{YELLOW}[tool done] {name} ({} bytes){RESET}", output.len());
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
    }
}

/// Ask the user whether a guarded tool may run, and wait for the answer.
pub fn ask_approval(call: &ToolCall) -> Approval {
    println!(
        "{YELLOW}[guardrail] {}({}){RESET}",
        call.name, call.arguments
    );
    print!("{YELLOW}Enter or y = run, n = stop, or type a reason to stop: {RESET}");
    // `print!` without a newline can sit in a buffer; `flush` makes it show up now.
    // If that fails we can still read the answer, so `let _ =` ignores the error.
    let _ = io::stdout().flush();

    let mut answer = String::new();
    match io::stdin().read_line(&mut answer) {
        // 0 bytes means the input was closed. A real Enter still gives us "\n".
        // If we can't get an answer, the safe choice is to stop.
        Ok(0) | Err(_) => Approval::Stopped { reason: None },
        Ok(_) => Approval::from_answer(&answer),
    }
}
