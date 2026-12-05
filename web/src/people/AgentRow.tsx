import { useState } from "react";
import { apps } from "../api/apps";
import type { HouseholdAgent } from "../api/agents.types";
import { Button } from "../ui/Button";
import { shortDate } from "./connectedAppText";
import { RenameAgent } from "./RenameAgent";

interface AgentRowProps {
  agent: HouseholdAgent;
  onChanged: () => void;
}

function lastUsed(agent: HouseholdAgent): string {
  return agent.last_used_at ? ` · used ${shortDate(agent.last_used_at)}` : "";
}

export function AgentRow({ agent, onChanged }: AgentRowProps) {
  const [isRenaming, setIsRenaming] = useState(false);
  const connectionId = agent.connection_id;
  const disconnect = async (id: string) => {
    await apps.disconnect(id);
    onChanged();
  };
  const renamed = () => {
    setIsRenaming(false);
    onChanged();
  };
  return (
    <li className="row">
      <span><strong>{agent.name}</strong> <span className="muted">works for {agent.person}{lastUsed(agent)}</span></span>
      {agent.is_mine && !isRenaming && (
        <span className="row-end">
          <Button aria-label={`Rename ${agent.name}`} onClick={() => setIsRenaming(true)}>Rename</Button>
          {connectionId && <Button aria-label={`Disconnect ${agent.name}`} onClick={() => disconnect(connectionId)}>Disconnect</Button>}
        </span>
      )}
      {isRenaming && <RenameAgent agent={agent} onDone={renamed} onCancel={() => setIsRenaming(false)} />}
    </li>
  );
}
