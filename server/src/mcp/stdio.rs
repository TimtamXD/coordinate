use std::io::{BufRead, Write};

use serde_json::Value;

use super::protocol::{PARSE_ERROR, RpcRequest, failure, success, tool_reply};
use super::session::{answer, client_name};
use crate::household::Household;
use crate::platform::errors::HouseholdResult;

pub fn serve_stdio(
    household: &Household,
    key: &str,
    input: impl BufRead,
    mut output: impl Write,
) -> HouseholdResult<()> {
    household.actor_for_key(key, None)?;
    let mut agent_name: Option<String> = None;
    for line in input.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<RpcRequest>(&line) {
            Ok(request) => {
                agent_name = client_name(&request).or(agent_name);
                match household.actor_for_key(key, agent_name.clone()) {
                    Ok(actor) => answer(household, &actor, request),
                    Err(problem) => request
                        .id
                        .map(|id| success(id, tool_reply(problem.to_string(), true))),
                }
            }
            Err(_) => Some(failure(
                Value::Null,
                PARSE_ERROR,
                "That wasn't a JSON-RPC request",
            )),
        };
        if let Some(reply) = reply {
            let _ = writeln!(output, "{reply}");
            let _ = output.flush();
        }
    }
    Ok(())
}
