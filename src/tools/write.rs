use std::path::PathBuf;

use anyhow::{Ok, Result, anyhow};
use lazy_static::lazy_static;
use serde_json::json;
use tokio::fs;

use crate::tools::Tool;

#[derive(Debug)]
pub struct WriteTool {
    id: String,
    file_path: PathBuf,
    content: String,
}

pub static NAME: &str = "Write";
lazy_static! {
    pub static ref FUNC_DESC: serde_json::Value = json!({
        "type": "function",
        "function": {
            "name": "Write",
            "description": "Write content to a file",
            "parameters": {
                "type": "object",
                "required": ["file_path", "content"],
                "properties": {
                    "file_path": {
                        "type": "string",
                        "description": "The path of the file to write to"
                    },
                    "content": {
                        "type": "string",
                        "description": "The content to write to the file"
                    }
                }
            }
        }
    });
}

impl WriteTool {
    pub fn new(id: &str, file_path: impl Into<PathBuf>, content: &str) -> WriteTool {
        WriteTool {
            id: id.to_string(),
            file_path: file_path.into(),
            content: content.to_string(),
        }
    }
}

impl Tool for WriteTool {
    fn func_desc(&self) -> &'static serde_json::Value {
        &FUNC_DESC
    }

    fn name(&self) -> &'static str {
        NAME
    }

    fn id(&self) -> &str {
        &self.id
    }

    fn arguments(&self) -> String {
        json!({
            "file_path": self.file_path,
            "content": self.content
        })
        .to_string()
    }

    async fn execute(&self) -> Result<String> {
        if self.file_path.is_dir() {
            Err(anyhow!("{} is a directory", self.file_path.display()))
        } else {
            if let Some(parent) = self.file_path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent).await?;
            }
            fs::write(&self.file_path, &self.content).await?;
            Ok("".to_string())
        }
    }
}
