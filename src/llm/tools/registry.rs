use serde_json::{Value, json};

use super::{ListTool, ReadTool, ShellTool, Tool, WriteTool};

/// The set of tools the model is allowed to call.
/// It can describe them to the model (`schemas`) and run one by name (`run`).
pub struct ToolRegistry {
    /// `Box<dyn Tool>`: each tool is a different type, so we store them behind
    /// a pointer and only remember "it implements Tool".
    tools: Vec<Box<dyn Tool>>,
}

impl ToolRegistry {
    /// A registry holding every tool we have. Add new tools here.
    pub fn new() -> Self {
        ToolRegistry {
            tools: vec![
                Box::new(ReadTool),
                Box::new(ListTool),
                Box::new(WriteTool),
                Box::new(ShellTool),
            ],
        }
    }

    /// Our tools, in the JSON shape the API expects in the "tools" field.
    pub fn schemas(&self) -> Vec<Value> {
        self.tools
            .iter()
            .map(|tool| {
                json!({
                    "type": "function",
                    "function": {
                        "name": tool.name(),
                        "description": tool.description(),
                        "parameters": tool.parameters()
                    }
                })
            })
            .collect()
    }

    /// Run the tool called `name`. Errors are returned as text so the model can read them.
    pub fn run(&self, name: &str, args_json: &str) -> String {
        let Some(tool) = self.tools.iter().find(|tool| tool.name() == name) else {
            return format!("error: no tool named `{name}`");
        };

        // The model sends its arguments as a JSON *string*, so parse it first.
        let args: Value = match serde_json::from_str(args_json) {
            Ok(args) => args,
            Err(e) => return format!("error: arguments are not valid JSON: {e}"),
        };

        match tool.call(&args) {
            Ok(output) => output,
            Err(e) => format!("error: {e}"),
        }
    }
}
