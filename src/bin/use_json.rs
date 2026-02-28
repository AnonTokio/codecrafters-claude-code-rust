use serde_json::json;

fn main() {
    let a = json!({"role": "assistant", "content": null});
    let b = &a["content"];
    let c = json!({"a_content": b});

    println!("a: {}", a);
    println!("b: {}", b);
    println!("c: {}", c);
}
