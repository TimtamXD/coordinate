use serde_json::Value;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt};

use super::agent_context::AgentContext;
use super::protocol::{PARSE_ERROR, RpcRequest, failure, success, tool_reply};
use super::session::{answer, client_name};
use crate::coordinate::Coordinate;
use crate::platform::errors::HouseholdResult;

const THIS_COMPUTER: &str = "this computer";

pub async fn serve_stdio(
    coordinate: &Coordinate,
    key: &str,
    input: impl AsyncBufRead + Unpin,
    mut output: impl AsyncWrite + Unpin,
) -> HouseholdResult<()> {
    coordinate.agent_access(key).await?;
    let mut agent_name: Option<String> = None;
    let mut lines = input.lines();
    while let Ok(Some(line)) = lines.next_line().await {
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<RpcRequest>(&line) {
            Ok(request) => {
                agent_name = client_name(&request).or(agent_name);
                match coordinate.agent_access(key).await {
                    Ok(mut access) => {
                        access.actor.agent = agent_name.clone().or(access.actor.agent);
                        let context = AgentContext {
                            coordinate: coordinate.clone(),
                            household: access.household,
                            actor: access.actor,
                            network: THIS_COMPUTER.into(),
                        };
                        answer(&context, request).await
                    }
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
            let _ = output.write_all(format!("{reply}\n").as_bytes()).await;
            let _ = output.flush().await;
        }
    }
    Ok(())
}
