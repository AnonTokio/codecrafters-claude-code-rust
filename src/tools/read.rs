use std::path::PathBuf;

use anyhow::{Ok, Result, anyhow};
use lazy_static::lazy_static;
use serde_json::json;
use tokio::fs;

use crate::tools::Tool;

pub static NAME: &str = "Read";
lazy_static! {
    pub static ref FUNC_DESC: serde_json::Value = json!({
        "type": "function",
        "function": {
            "name": "Read",
            "description": "Read and return the contents of a file",
            "parameters": {
                "type": "object",
                "properties": {
                    "file_path": {
                        "type": "string",
                        "description": "The path to the file to read"
                    }
                },
                "required": ["file_path"]
            }
        }
    });
}

#[derive(Debug)]
pub struct ReadTool {
    id: String,
    file_path: PathBuf,
}

impl ReadTool {
    pub fn new(id: &str, file_path: impl Into<PathBuf>) -> ReadTool {
        ReadTool {
            id: id.to_string(),
            file_path: file_path.into(),
        }
    }
}

impl Tool for ReadTool {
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
            "file_path": self.file_path
        })
        .to_string()
    }

    async fn execute(&self) -> Result<String> {
        if !self.file_path.exists() {
            Err(anyhow!("{} does not exits", self.file_path.display()))
        } else if !self.file_path.is_file() {
            Err(anyhow!("{} is not a file", self.file_path.display()))
        } else {
            let content = fs::read_to_string(&self.file_path).await?;
            Ok(content)
        }
    }
}
