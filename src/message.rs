use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub enum Message {
    User(UserMessage),
    Assistant(AssistantMessage),
    Tool(ToolMessage),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserMessage {
    role: &'static str,
    content: String,
}

impl UserMessage {
    pub fn new(role: &'static str, content: String) -> UserMessage {
        UserMessage { role, content }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AssistantMessage {
    role: &'static str,
    content: Option<String>,
}

impl AssistantMessage {
    pub fn new(role: &'static str, content: Option<String>) -> AssistantMessage {
        AssistantMessage { role, content }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolMessage {
    role: &'static str,
    content: String,
}

impl ToolMessage {
    pub fn new(role: &'static str, content: String) -> ToolMessage {
        ToolMessage { role, content }
    }
}
