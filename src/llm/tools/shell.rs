use std::process::{Command, Stdio};

use harness_macros::tool;

/// The most characters one call may return, so that a noisy command
/// can't fill the whole context window.
const CHAR_LIMIT: usize = 10_000;

// The model reads this doc comment, so it must name the shell we really use. `cfg_attr` adds
// a doc line only when compiling for the matching OS.
#[cfg_attr(
    windows,
    doc = "Run a command in Windows PowerShell. To run several commands, separate them with `;`, not `&&`."
)]
#[cfg_attr(not(windows), doc = "Run a command in the Unix shell `sh`.")]
/// Returns its exit code and what it printed.
/// It starts in the directory the harness runs in. Every call is a new shell, so `cd` and
/// variables are not remembered.
/// The command can't ask for keyboard input, and must finish by itself: don't start servers.
/// If the output is very long, only the end of it is returned.
#[tool]
pub fn shell(command: String) -> String {
    // `Command` describes a program to start; nothing runs yet.
    // `cfg!(windows)` is true if the program was compiled for Windows.
    let mut shell = if cfg!(windows) {
        // Windows PowerShell prints in an old encoding by default. Rust text is UTF-8, so ask for that.
        let script = format!("[Console]::OutputEncoding = [Text.Encoding]::UTF8; {command}");
        let mut powershell = Command::new("powershell");
        powershell.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
        powershell
    } else {
        // macOS and Linux always have `sh`. `-c` means: run the next argument as a command.
        let mut sh = Command::new("sh");
        sh.args(["-c", &command]);
        sh
    };

    // `output()` starts it, waits for it to end, and collects what it printed
    // instead of letting it go to our screen.
    let result = shell
        // No keyboard for the command, or it could steal what the user types to the harness.
        .stdin(Stdio::null())
        .output();

    // Err here means the shell itself didn't start. A command that ran and failed is still Ok.
    let output = match result {
        Ok(output) => output,
        Err(e) => return format!("error starting the shell: {e}"),
    };

    // A program prints to two places: stdout (normal output) and stderr (errors).
    // Both are raw bytes; `from_utf8_lossy` makes text, replacing invalid bytes with `�`.
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&output.stderr));

    // Count characters, not bytes: cutting a String in the middle of a character would panic.
    let total = text.chars().count();
    if total > CHAR_LIMIT {
        // Keep the end, because errors and summaries are usually printed last.
        let end: String = text.chars().skip(total - CHAR_LIMIT).collect();
        text = format!("[only the last {CHAR_LIMIT} of {total} characters]\n{end}");
    }

    // `status` prints as "exit code: 0". 0 means success, so the model can tell if it worked.
    format!("{}\n{text}", output.status)
}
