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
    pub fn new(id: String, file_path: impl Into<PathBuf>) -> ReadTool {
        ReadTool {
            id,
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

    async fn execute(&self) -> Result<()> {
        if !self.file_path.exists() {
            Err(anyhow!("{} does not exits", self.file_path.display()))
        } else if !self.file_path.is_file() {
            Err(anyhow!("{} is not a file", self.file_path.display()))
        } else {
            let content = fs::read_to_string(&self.file_path).await?;
            print!("{}", content);
            Ok(())
        }
    }
}
