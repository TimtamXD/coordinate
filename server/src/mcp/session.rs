use std::time::Instant;

use serde_json::{Value, json};

use super::agent_context::AgentContext;
use super::billing_tools::{billing_tools, call_billing_tool};
use super::household_tool_calls::call_household_tool;
use super::protocol::{
    INVALID_PARAMS, METHOD_NOT_FOUND, RpcRequest, SUPPORTED_PROTOCOL_VERSIONS, failure, success,
    tool_reply,
};
use super::tool_calls::{ToolOutcome, call_tool};
use super::tool_catalogue::household_tools;
use crate::billing::look_only::tool_changes_things;
use crate::event_log::labels::{UNKNOWN_TOOL, WORKED, problem_label};
use crate::event_log::model::{EventKind, NewEvent, WhoAsked};
use crate::http::request_log::milliseconds_since;
use crate::platform::errors::HouseholdResult;

const SERVER_NAME: &str = "coordinate";
const INSTRUCTIONS: &str = "Coordinate is a household's shared dashboard. Use it to plan chores between people, keep the fridge and house inventory, keep a shopping list, and post conversation notes. Every change shows in the dashboard with an undo.";

pub async fn answer(context: &AgentContext, request: RpcRequest) -> Option<Value> {
    let id = request.id?;
    let reply = match request.method.as_str() {
        "initialize" => success(id, initialize_result(&request.params)),
        "ping" => success(id, json!({})),
        "tools/list" => success(id, json!({ "tools": offered_tools(context) })),
        "tools/call" => call(context, id, &request.params).await,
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

async fn outcome(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    if tool_changes_things(tool_name) {
        context
            .coordinate
            .require_changes_allowed(context.household.id(), &context.actor)
            .await?;
    }
    if let ToolOutcome::Answer(answer) = call_billing_tool(context, tool_name, &arguments).await? {
        return Ok(ToolOutcome::Answer(answer));
    }
    match call_household_tool(context, tool_name, arguments.clone()).await? {
        ToolOutcome::UnknownTool => {
            call_tool(&context.household, &context.actor, tool_name, arguments).await
        }
        answered => Ok(answered),
    }
}

fn offered_tools(context: &AgentContext) -> Vec<Value> {
    let mut tools = household_tools();
    if context.coordinate.has_billing() {
        tools.extend(billing_tools());
    }
    tools
}

fn logged_tool_name(tool_name: &str) -> String {
    let is_offered = household_tools()
        .into_iter()
        .chain(billing_tools())
        .any(|tool| tool["name"].as_str() == Some(tool_name));
    if is_offered { tool_name } else { UNKNOWN_TOOL }.to_string()
}

fn outcome_label(result: &HouseholdResult<ToolOutcome>) -> &'static str {
    match result {
        Ok(ToolOutcome::Answer(_)) => WORKED,
        Ok(ToolOutcome::UnknownTool) => UNKNOWN_TOOL,
        Err(problem) => problem_label(problem),
    }
}

async fn logged_outcome(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let started = Instant::now();
    let result = outcome(context, tool_name, arguments).await;
    context
        .coordinate
        .log_event(NewEvent {
            kind: EventKind::ToolCall,
            name: logged_tool_name(tool_name),
            outcome: outcome_label(&result),
            status: None,
            duration_ms: milliseconds_since(started),
            who_asked: WhoAsked::acting_in(context.household.id(), &context.actor),
        })
        .await;
    result
}

async fn call(context: &AgentContext, id: Value, params: &Value) -> Value {
    let tool_name = params["name"].as_str().unwrap_or_default();
    let arguments = params.get("arguments").cloned().unwrap_or(Value::Null);
    match logged_outcome(context, tool_name, arguments).await {
        Ok(ToolOutcome::Answer(text)) => success(id, tool_reply(text, false)),
        Ok(ToolOutcome::UnknownTool) => failure(
            id,
            INVALID_PARAMS,
            &format!("There is no tool called {tool_name}"),
        ),
        Err(problem) => success(id, tool_reply(problem.to_string(), true)),
    }
}
