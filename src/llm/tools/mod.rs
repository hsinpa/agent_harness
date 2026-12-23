//! Tools the model can call.
//!
//! Every tool has the same shape (the `Tool` trait), so the harness can keep
//! a list of tools and treat them all alike without knowing what each one does.

use serde_json::Value;

mod list;
mod read;
mod registry;
mod shell;
mod write;

pub use list::ListTool;
pub use read::ReadTool;
pub use registry::ToolRegistry;
pub use shell::ShellTool;
pub use write::WriteTool;

/// What every tool must provide. The `#[tool]` macro writes this impl for you.
pub trait Tool {
    /// The name the model uses to call the tool, e.g. `"read"`.
    fn name(&self) -> &str;

    /// What the tool does, shown to the model so it knows when to use it.
    fn description(&self) -> &str;

    /// JSON schema of the arguments: an object with "type", "properties" and "required".
    fn parameters(&self) -> Value;

    /// Run the tool. `args` is the model's arguments, already parsed from its
    /// JSON string into a `Value`. Err means the arguments were wrong.
    fn call(&self, args: &Value) -> Result<String, String>;
}

/// A Rust type that can be a tool parameter: it knows its JSON type name
/// and how to read itself out of a JSON value.
pub trait ToolParam {
    /// JSON schema type name, e.g. `"string"`.
    fn json_type() -> &'static str;

    /// Convert from JSON. `None` if the value has the wrong type.
    fn from_json(value: &Value) -> Option<Self>
    where
        Self: Sized;
}

impl ToolParam for String {
    fn json_type() -> &'static str {
        "string"
    }

    fn from_json(value: &Value) -> Option<Self> {
        value.as_str().map(|s| s.to_string())
    }
}

/// A whole number that is not negative, e.g. a line number.
impl ToolParam for usize {
    fn json_type() -> &'static str {
        "integer"
    }

    fn from_json(value: &Value) -> Option<Self> {
        // JSON gives a `u64`. `try_from` fails instead of cutting off a number that is too big.
        value.as_u64().and_then(|n| usize::try_from(n).ok())
    }
}
