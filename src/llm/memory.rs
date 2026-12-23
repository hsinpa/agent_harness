use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    /// Standing instructions from the harness, sent before the conversation.
    System,
    User,
    Assistant,
    /// The result of running a tool, sent back to the model.
    Tool,
}

impl Role {
    /// The string the API expects in the "role" field.
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::System => "system",
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::Tool => "tool",
        }
    }
}

/// One tool call the model asked for.
#[derive(Debug, Clone)]
pub struct ToolCall {
    /// Made up by the model; the tool result must repeat it so the two match up.
    pub id: String,
    /// Which tool, e.g. "read".
    pub name: String,
    /// The arguments, as the JSON *string* the model sent, e.g. `{"path":"Cargo.toml"}`.
    pub arguments: String,
}

#[derive(Debug, Clone)]
pub struct MessageSlot {
    // system, user, assistant or tool
    message_role: Role,

    // readable body of message
    content: String,

    // only from llm, its thinking process
    thinking_content: Option<String>,

    // only from llm: the tools it asked to run (empty if none)
    tool_calls: Vec<ToolCall>,

    // only for Role::Tool: which tool call this is the result of
    tool_call_id: Option<String>,
}
impl MessageSlot {
    pub fn new(role: Role, content: String) -> Self {
        MessageSlot {
            message_role: role,
            content,
            thinking_content: None,
            tool_calls: Vec::new(),
            tool_call_id: None,
        }
    }

    /// A tool's output, answering the tool call with id `tool_call_id`.
    pub fn tool_result(tool_call_id: String, output: String) -> Self {
        let mut slot = MessageSlot::new(Role::Tool, output);
        slot.tool_call_id = Some(tool_call_id);
        slot
    }

    pub fn with_thinking(mut self, thinking: Option<String>) -> Self {
        self.thinking_content = thinking;
        self
    }

    pub fn with_tool_calls(mut self, tool_calls: Vec<ToolCall>) -> Self {
        self.tool_calls = tool_calls;
        self
    }

    pub fn tool_calls(&self) -> &[ToolCall] {
        &self.tool_calls
    }

    pub fn tool_call_id(&self) -> Option<&str> {
        self.tool_call_id.as_deref()
    }

    pub fn role(&self) -> Role {
        self.message_role
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    #[allow(dead_code)] // not used yet: nothing reads stored thinking back
    pub fn thinking(&self) -> Option<&str> {
        self.thinking_content.as_deref()
    }
}

pub struct LLMMemory {
    // the whole conversation, oldest message first
    memories: Vec<Rc<MessageSlot>>,
}

impl LLMMemory {
    pub fn new() -> Self {
        LLMMemory { memories: Vec::new() }
    }

    pub fn all(&self) -> &[Rc<MessageSlot>] {
        &self.memories
    }

    pub fn push(&mut self, slot: MessageSlot) {
        self.memories.push(Rc::new(slot));
    }

    #[allow(dead_code)] // not used yet: for a `/clear` command later
    pub fn clear(&mut self) {
        self.memories.clear();
    }
}