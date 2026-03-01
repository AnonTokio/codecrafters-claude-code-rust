use std::path::PathBuf;

use anyhow::{Ok, Result, anyhow};
use serde_json::json;
use tokio::fs;

use crate::tools::Tool;

pub struct ReadTool {
    id: String,
    file_path: PathBuf,
}

impl ReadTool {
    pub fn new(id: impl Into<String>, file_path: impl Into<PathBuf>) -> ReadTool {
        ReadTool {
            id: id.into(),
            file_path: file_path.into(),
        }
    }
}

impl Tool for ReadTool {
    fn func_desc() -> serde_json::Value {
        json!({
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
        })
    }

    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Read"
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
