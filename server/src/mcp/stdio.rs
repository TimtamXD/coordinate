use std::io::{BufRead, Write};

use serde_json::Value;

use super::protocol::{PARSE_ERROR, RpcRequest, failure};
use super::session::{answer, client_name};
use crate::household::Household;
use crate::platform::errors::HouseholdResult;

pub fn serve_stdio(
    household: &Household,
    key: &str,
    input: impl BufRead,
    mut output: impl Write,
) -> HouseholdResult<()> {
    let mut actor = household.actor_for_key(key, None)?;
    for line in input.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<RpcRequest>(&line) {
            Ok(request) => {
                if let Some(agent_name) = client_name(&request) {
                    actor.agent = Some(agent_name);
                }
                answer(household, &actor, request)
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
