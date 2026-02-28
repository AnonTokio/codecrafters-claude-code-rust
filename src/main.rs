use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, process};

// mod message;
mod tools;

use crate::tools::{Tool, parse_tool, read::ReadTool};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    pub prompt: String,
}

fn init_client() -> Client<OpenAIConfig> {
    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    Client::with_config(config)
}

fn build_request(messages: &[Value]) -> Value {
    json!({
        "messages": messages,
        "model": "anthropic/claude-haiku-4.5",
        // "model": "stepfun/step-3.5-flash:free",
        // "model": "arcee-ai/trinity-large-preview:free",
        // "model": "nvidia/nemotron-3-nano-30b-a3b:free",
        "tools": [ReadTool::func_desc()]
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let client = init_client();

    let mut messages = vec![json!({"role":"user","content":args.prompt})];

    let mut response: Value = client.chat().create_byot(build_request(&messages)).await?;
    let mut resp_msg = &response["choices"][0]["message"];
    dbg!(&resp_msg);

    while let Some(tool_calls) = resp_msg.get("tool_calls")
        && let Some(tool_calls) = tool_calls.as_array()
        && !tool_calls.is_empty()
    {
        let mut assistant_tool_calls = vec![];
        let mut tool_messages = vec![];
        for tool_call in tool_calls {
            match parse_tool(tool_call) {
                Ok(tool_call) => {
                    assistant_tool_calls.push(json!({
                        "id": tool_call.id(),
                        "type": "function",
                        "function": {
                            "name": tool_call.name(),
                            "arguments": tool_call.arguments()
                        }
                    }));

                    match tool_call.execute().await {
                        Ok(content) => {
                            tool_messages.push(json!({
                               "role": "tool",
                               "tool_call_id": tool_call.id(),
                               "content": content
                            }));
                        }
                        Err(err) => eprintln!("{}", err),
                    }
                }
                Err(err) => eprintln!("{}", err),
            }
        }

        let assistant_msg = json!({
            "role": "assistant",
            "content": resp_msg.get("content").unwrap_or(&Value::Null),
            "tool_calls": assistant_tool_calls
        });
        messages.push(assistant_msg);
        messages.append(&mut tool_messages);

        dbg!(&messages);

        let request_message = build_request(&messages);
        response = client.chat().create_byot(request_message).await?;
        resp_msg = &response["choices"][0]["message"];
        dbg!(&resp_msg);
    }

    resp_msg = &response["choices"][0]["message"];
    dbg!(&resp_msg);

    let content = &resp_msg["content"];
    messages.push(json!({"role": "assistant", "content": content}));

    if let Some(s) = content.as_str() {
        println!("{}", s);
    }

    Ok(())
}
