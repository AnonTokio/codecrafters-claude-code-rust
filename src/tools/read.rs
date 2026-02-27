use serde_json::json;

use crate::tools::Tool;

pub struct ReadTool;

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
}
