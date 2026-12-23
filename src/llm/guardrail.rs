//! The guardrail: some tools may only run after the user says yes.
//!
//! This file holds the rules (which tools are guarded, what an answer means,
//! what the model is told). It never prints or reads the keyboard itself:
//! asking the user is the job of the `approve` callback passed to `chat`.

/// Tools that need the user's approval before they run. Add tool names here.
const GUARDED_TOOLS: &[&str] = &["write", "shell"];

/// The user's decision about one guarded tool call.
pub enum Approval {
    /// Run the tool.
    Approved,
    /// Don't run it. The user may have said why.
    Stopped { reason: Option<String> },
}

impl Approval {
    /// Turn what the user typed into a decision:
    /// Enter / `y` / `yes` = run, `n` / `no` = stop, any other text = stop, with that text as the reason.
    pub fn from_answer(answer: &str) -> Self {
        let answer = answer.trim();

        // Lowercase first, so "No" and "NO" count as "no", and "Y" counts as "y".
        match answer.to_lowercase().as_str() {
            "" | "y" | "yes" => Approval::Approved,
            "n" | "no" => Approval::Stopped { reason: None },
            _ => Approval::Stopped {
                reason: Some(answer.to_string()),
            },
        }
    }
}

/// Must the user approve this tool before it runs?
pub fn needs_approval(tool_name: &str) -> bool {
    GUARDED_TOOLS.contains(&tool_name)
}

/// The text saved to memory in place of the tool's output, so the model knows
/// the user stopped the call (and doesn't mistake it for an error to retry).
pub fn stop_message(reason: Option<&str>) -> String {
    match reason {
        Some(reason) => {
            format!("The user stopped this tool call, so it was not run. The user said: {reason}")
        }
        None => "The user stopped this tool call, so it was not run. \
                 Do not try it again unless the user asks."
            .to_string(),
    }
}
