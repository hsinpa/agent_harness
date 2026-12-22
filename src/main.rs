use std::io;

mod console;
mod llm;

use llm::{LLMMemory, LlmClient, MessageSlot, Role};

/// llama.cpp's `llama-server` exposes an OpenAI-compatible chat endpoint.
const LLAMA_URL: &str = "http://localhost:9931/v1/chat/completions";
/// The server runs in router mode, so every request must name a model (see GET /v1/models).
const MODEL: &str = "Qwen4-35B-A3B-UD-Q4_K_M-00001-of-00002";

fn main() {
    let client = LlmClient::new(LLAMA_URL, MODEL);
    // The conversation history. `mut` because we push into it every turn.
    let mut memory = LLMMemory::new();

    {
        use llm::tools::{ReadTool, Tool};
        use serde_json::json;

        let tool = ReadTool;
        println!("name: {}", tool.name());
        println!("description: {}", tool.description());
        println!("parameters: {}", tool.parameters());
        match tool.call(&json!({ "path": "Cargo.toml" })) {
            Ok(text) => println!("call result:\n{text}"),
            Err(e) => println!("call error: {e}"),
        }
        println!("bad call: {:?}", tool.call(&json!({ "wrong": 1 })));
    }

    println!("Chat with llama (type 'exit' to quit)");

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
        
        memory.push(MessageSlot::new(Role::User, user_input.trim().to_string()));

        // `&mut memory`: chat may add to the history (tool calls, results, reply).
        // `&console::print_event`: the listener that shows each event as it happens.
        // `&console::ask_approval`: asks the user before a guarded tool runs.
        if let Err(e) = client.chat(&mut memory, &console::print_event, &console::ask_approval) {
            eprintln!("Request failed: {e}");
        }
    }
}
