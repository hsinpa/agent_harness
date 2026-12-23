//! The system prompt: standing instructions the model sees before the conversation.
//!
//! It is not part of `LLMMemory`. Memory holds what was said, and gets cleared by
//! `/new` and `/compact`; these instructions must survive both.

use std::env;
use std::process::Command;

/// Who the model is, and how it should behave. The tools are not listed here:
/// the model already gets their descriptions in the request's `tools` field.
const INSTRUCTIONS: &str = "\
You are a coding assistant running inside a small agent harness. \
You help the user by listing, reading, and writing files, and by running terminal commands.

Rules:
- Look before you answer: use your tools to check files instead of guessing what they contain.
- Read all of an existing file before you write to it. `write` replaces the whole file, so include everything that should stay.
- Use `list`, `read` and `write` for files. Use `shell` for what they can't do, such as building, testing, or git.
- Do only what the user asked.
- If the user stops a tool call, do not retry it. Follow their reason, or ask what they want instead.
- Be concise. Show file paths clearly.";

/// Build the full system prompt: the instructions, plus facts only the harness knows.
pub fn build() -> String {
    // `OS` is fixed when the program is compiled: "windows", "macos", "linux"...
    let mut prompt = format!("{INSTRUCTIONS}\n\nOperating system: {}", env::consts::OS);

    // `current_dir` can fail (e.g. the folder was deleted), so it returns a Result.
    // The prompt is still useful without the directory, so on Err we just leave it out.
    if let Ok(dir) = env::current_dir() {
        // Windows paths use `\`, which needs escaping in the model's JSON arguments. `/` works too.
        let dir = dir.display().to_string().replace('\\', "/");
        prompt.push_str(&format!("\nCurrent directory: {dir}"));
    }

    if let Some(date) = today() {
        prompt.push_str(&format!("\nToday's date: {date}"));
    }

    prompt
}

/// Today's local date, e.g. "2026-01-31", or `None` if we can't get it.
/// Rust's standard library has a clock but no calendar or time zones, so we ask the OS:
/// PowerShell on Windows, the `date` program on macOS and Linux.
fn today() -> Option<String> {
    let output = if cfg!(windows) {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-Date -Format yyyy-MM-dd",
            ])
            .output()
    } else {
        Command::new("date").arg("+%Y-%m-%d").output()
    }
    .ok()?; // `.ok()` turns the Result into an Option; `?` returns None if it failed

    let date = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if date.is_empty() { None } else { Some(date) }
}
