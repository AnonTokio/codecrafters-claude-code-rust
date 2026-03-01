use std::process;

use anyhow::{Ok, Result, anyhow};
use lazy_static::lazy_static;
use serde_json::json;

use crate::tools::Tool;

pub const NAME: &str = "Bash";
lazy_static! {
    pub static ref FUNC_DESC: serde_json::Value = json!({
        "type": "function",
        "function": {
            "name": "Bash",
            "description": "Execute a shell command",
            "parameters": {
                "type": "object",
                "required": ["command"],
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "The command to execute"
                    }
                }
            }
        }
    });
}

#[derive(Debug)]
pub struct BashTool {
    id: String,
    command: String,
}

impl BashTool {
    pub fn new(id: &str, command: &str) -> BashTool {
        BashTool {
            id: id.to_string(),
            command: command.to_string(),
        }
    }
}

impl Tool for BashTool {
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
            "command": self.command
        })
        .to_string()
    }

    async fn execute(&self) -> Result<String> {
        #[cfg(target_os = "windows")]
        let output = process::Command::new("cmd")
            .arg("/C")
            .arg(&self.command)
            .output()?;
        #[cfg(not(target_os = "windows"))]
        let output = process::Command::new("sh")
            .arg("-c")
            .arg(&self.command)
            .output()?;

        let exec_res = format!(
            "stdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if output.status.success() {
            Ok(exec_res)
        } else {
            Err(anyhow!(exec_res))
        }
    }
}
