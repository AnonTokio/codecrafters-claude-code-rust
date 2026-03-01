pub mod read;
pub mod write;

use std::collections::HashMap;

use anyhow::{Ok, Result, anyhow};

use read::ReadTool;

pub trait Tool {
    fn func_desc() -> serde_json::Value;
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn arguments(&self) -> String;
    async fn execute(&self) -> Result<String>;
}

pub fn parse_tool(tool_call: &serde_json::Value) -> Result<Box<impl Tool>> {
    if let Some(id) = tool_call.get("id").and_then(|v| v.as_str())
        && let Some(func) = tool_call.get("function")
        && let Some(name) = func.get("name").and_then(|v| v.as_str())
        && let Some(arguments) = func.get("arguments").and_then(|v| v.as_str())
    {
        match name {
            "Read" => {
                let arguments: HashMap<&str, &str> = serde_json::from_str(arguments)?;
                if let Some(file_path) = arguments.get("file_path") {
                    Ok(Box::new(ReadTool::new(id, file_path)))
                } else {
                    Err(anyhow!(
                        "Missing function Read's `file_path` argument: {:#?}",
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
