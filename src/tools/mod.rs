pub mod read;

pub trait Tool {
    fn func_desc() -> serde_json::Value;
}
