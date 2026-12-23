use std::io;

mod console;
mod llm;

use llm::{LLMMemory, LlmClient, MessageSlot, Role};

/// llama.cpp's `llama-server` exposes an OpenAI-compatible chat endpoint.
const LLAMA_URL: &str = "http://localhost:9931/v1/chat/completions";
/// The server runs in router mode, so every request must name a model (see GET /v1/models).
const MODEL: &str = "Qwen4-35B-A3B-UD-Q4_K_M-00001-of-00002";
/// How many tokens the model can see at once. Must match the server's `-c` value.
const CONTEXT_SIZE: u64 = 8192;

fn main() {
    let client = LlmClient::new(LLAMA_URL, MODEL);
    let mut memory = LLMMemory::new();

    console::print_welcome();

    loop {
        let mut user_input = String::new();

        io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read line");

        if user_input.trim() == "exit" {
            break;
        }

        if user_input.trim() == "" {
            continue;
        }

        // Start over: forget the conversation, and wipe the screen to match.
        if user_input.trim() == "/new" {
            memory.clear();
            console::clear_screen();
            console::print_welcome();
            continue;
        }

        // A command for the harness itself: it is not sent to the model as a message.
        if user_input.trim() == "/compact" {
            match llm::compact(&client, &mut memory) {
                Ok(summary) => console::print_compacted(&summary),
                Err(e) => eprintln!("Compact failed: {e}"),
            }
            continue;
        }
        
        memory.push(MessageSlot::new(Role::User, user_input.trim().to_string()));

        if let Err(e) = client.chat(&mut memory, &console::print_event, &console::ask_approval) {
            eprintln!("Request failed: {e}");
        }
    }
}
