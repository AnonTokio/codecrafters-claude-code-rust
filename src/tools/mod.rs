pub mod bash;
pub mod read;
pub mod write;

use std::collections::HashMap;

use anyhow::{Ok, Result, anyhow};

use crate::tools::{bash::BashTool, read::ReadTool, write::WriteTool};

pub trait Tool {
    fn func_desc(&self) -> &'static serde_json::Value;
    fn name(&self) -> &'static str;
    fn id(&self) -> &str;
    fn arguments(&self) -> String;
    async fn execute(&self) -> Result<String>;
}

#[derive(Debug)]
pub enum ToolCall {
    Read(ReadTool),
    Write(WriteTool),
    Bash(BashTool),
}

impl Tool for ToolCall {
    fn func_desc(&self) -> &'static serde_json::Value {
        match self {
            ToolCall::Read(t) => t.func_desc(),
            ToolCall::Write(t) => t.func_desc(),
            ToolCall::Bash(t) => t.func_desc(),
        }
    }

    fn name(&self) -> &'static str {
        match self {
            ToolCall::Read(t) => t.name(),
            ToolCall::Write(t) => t.name(),
            ToolCall::Bash(t) => t.name(),
        }
    }

    fn id(&self) -> &str {
        match self {
            ToolCall::Read(t) => t.id(),
            ToolCall::Write(t) => t.id(),
            ToolCall::Bash(t) => t.id(),
        }
    }

    fn arguments(&self) -> String {
        match self {
            ToolCall::Read(t) => t.arguments(),
            ToolCall::Write(t) => t.arguments(),
            ToolCall::Bash(t) => t.arguments(),
        }
    }

    async fn execute(&self) -> Result<String> {
        match self {
            ToolCall::Read(t) => t.execute().await,
            ToolCall::Write(t) => t.execute().await,
            ToolCall::Bash(t) => t.execute().await,
        }
    }
}

pub fn parse_tool(tool_call: &serde_json::Value) -> Result<ToolCall> {
    if let Some(id) = tool_call.get("id").and_then(|v| v.as_str())
        && let Some(func) = tool_call.get("function")
        && let Some(name) = func.get("name").and_then(|v| v.as_str())
        && let Some(arguments) = func.get("arguments").and_then(|v| v.as_str())
    {
        let arguments: HashMap<String, String> = serde_json::from_str(arguments)?;
        match name {
            read::NAME => {
                if let Some(file_path) = arguments.get("file_path") {
                    Ok(ToolCall::Read(ReadTool::new(id, file_path)))
                } else {
                    Err(anyhow!(
                        "Missing function Read's `file_path` argument: {:#?}",
                        arguments
                    ))
                }
            }
            write::NAME => {
                if let Some(file_path) = arguments.get("file_path")
                    && let Some(content) = arguments.get("content")
                {
                    Ok(ToolCall::Write(WriteTool::new(id, file_path, content)))
                } else {
                    Err(anyhow!(
                        "Missing function Write's `file_path` or `content` arguments: {:#?}",
                        arguments
                    ))
                }
            }
            bash::NAME => {
                if let Some(command) = arguments.get("command") {
                    Ok(ToolCall::Bash(BashTool::new(id, command)))
                } else {
                    Err(anyhow!(
                        "Missing function Bash's `command` arguments: {:#?}",
                        arguments
                    ))
                }
            }
            _ => Err(anyhow!("Unknown tool: {}", name)),
        }
    } else {
        Err(anyhow!("Missing parameters: {}", tool_call))
    }
}
