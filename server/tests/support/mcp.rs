use super::*;

pub async fn send(
    app: &Router,
    method: &str,
    path: &str,
    key: Option<&str>,
    body: Option<Value>,
) -> Reply {
    let visit = Visit::new(app);
    match key {
        Some(key) => visit.with_key(key).send(method, path, body).await,
        None => visit.send(method, path, body).await,
    }
}

pub fn rpc(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
}

pub fn call(tool: &str, arguments: Value) -> Value {
    rpc("tools/call", json!({"name": tool, "arguments": arguments}))
}

pub fn tool_text(reply: &Value) -> String {
    reply["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

pub struct ToolAnswer {
    pub is_error: bool,
    pub text: String,
}

impl ToolAnswer {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text)
            .unwrap_or_else(|_| panic!("tool answer was not JSON: {}", self.text))
    }

    pub fn field(&self, path: &[&str]) -> String {
        text_at(&self.json(), path)
    }
}

pub async fn agent_uses(app: &Router, key: &str, tool: &str, arguments: Value) -> ToolAnswer {
    let reply = send(app, "POST", "/mcp", Some(key), Some(call(tool, arguments))).await;
    ToolAnswer {
        is_error: reply.body["result"]["isError"] == json!(true),
        text: tool_text(&reply.body),
    }
}
