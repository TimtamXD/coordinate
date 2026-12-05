use serde_json::{Value, json};

use super::protocol::{
    INVALID_PARAMS, METHOD_NOT_FOUND, RpcRequest, SUPPORTED_PROTOCOL_VERSIONS, failure, success,
    tool_reply,
};
use super::tool_calls::{ToolOutcome, call_tool};
use super::tool_catalogue::household_tools;
use crate::household::Household;
use crate::members::model::Actor;

const SERVER_NAME: &str = "coordinate";
const INSTRUCTIONS: &str = "Coordinate is a household's shared dashboard. Use it to plan chores between people, keep the fridge and house inventory, keep a shopping list, and post conversation notes. Every change shows in the dashboard with an undo.";

pub async fn answer(household: &Household, actor: &Actor, request: RpcRequest) -> Option<Value> {
    let id = request.id?;
    let reply = match request.method.as_str() {
        "initialize" => success(id, initialize_result(&request.params)),
        "ping" => success(id, json!({})),
        "tools/list" => success(id, json!({ "tools": household_tools() })),
        "tools/call" => call(household, actor, id, &request.params).await,
        _ => failure(id, METHOD_NOT_FOUND, "Coordinate doesn't offer that method"),
    };
    Some(reply)
}

pub fn client_name(request: &RpcRequest) -> Option<String> {
    if request.method != "initialize" {
        return None;
    }
    request.params["clientInfo"]["name"]
        .as_str()
        .map(str::to_string)
}

fn agreed_protocol_version(params: &Value) -> &'static str {
    let asked_for = params["protocolVersion"].as_str().unwrap_or_default();
    SUPPORTED_PROTOCOL_VERSIONS
        .into_iter()
        .find(|version| *version == asked_for)
        .unwrap_or(SUPPORTED_PROTOCOL_VERSIONS[0])
}

fn initialize_result(params: &Value) -> Value {
    json!({
        "protocolVersion": agreed_protocol_version(params),
        "capabilities": { "tools": {} },
        "serverInfo": { "name": SERVER_NAME, "version": env!("CARGO_PKG_VERSION") },
        "instructions": INSTRUCTIONS
    })
}

async fn call(household: &Household, actor: &Actor, id: Value, params: &Value) -> Value {
    let tool_name = params["name"].as_str().unwrap_or_default();
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
    match call_tool(household, actor, tool_name, arguments).await {
        Ok(ToolOutcome::Answer(text)) => success(id, tool_reply(text, false)),
        Ok(ToolOutcome::UnknownTool) => failure(
            id,
            INVALID_PARAMS,
            &format!("There is no tool called {tool_name}"),
        ),
        Err(problem) => success(id, tool_reply(problem.to_string(), true)),
    }
}
