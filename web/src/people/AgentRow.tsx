import { useState } from "react";
import { apps } from "../api/apps";
import { avatarsApi } from "../api/avatars";
import type { HouseholdAgent } from "../api/agents.types";
import { Avatar } from "../avatars/Avatar";
import { agentChoices } from "../avatars/avatarChoices";
import { AvatarPicker } from "../avatars/AvatarPicker";
import { Button } from "../ui/Button";
import { shortDate } from "./connectedAppText";
import { RenameAgent } from "./RenameAgent";

interface AgentRowProps {
  agent: HouseholdAgent;
  onChanged: () => void;
}

type Editing = "nothing" | "name" | "avatar";

function lastUsed(agent: HouseholdAgent): string {
  return agent.last_used_at ? ` · used ${shortDate(agent.last_used_at)}` : "";
}

export function AgentRow({ agent, onChanged }: AgentRowProps) {
  const [editing, setEditing] = useState<Editing>("nothing");
  const connectionId = agent.connection_id;
  const stopEditing = () => setEditing("nothing");
  const disconnect = async (id: string) => {
    await apps.disconnect(id);
    onChanged();
  };
  const changed = () => {
    stopEditing();
    onChanged();
  };
  const pickAvatar = async (avatar: string) => {
    await avatarsApi.pickForAgent(agent.given_name, avatar);
    onChanged();
  };
  return (
    <li className="row">
      <span className="row-who">
        <Avatar look={{ kind: "agent", avatar: agent.avatar }} label={`${agent.name}'s avatar, ${agent.avatar}`} />
        <span><strong>{agent.name}</strong> <span className="muted">works for {agent.person}{lastUsed(agent)}</span></span>
      </span>
      {agent.is_mine && editing === "nothing" && (
        <span className="row-end">
          <Button aria-label={`Change ${agent.name}'s avatar`} onClick={() => setEditing("avatar")}>Change avatar</Button>
          <Button aria-label={`Rename ${agent.name}`} onClick={() => setEditing("name")}>Rename</Button>
          {connectionId && <Button aria-label={`Disconnect ${agent.name}`} onClick={() => disconnect(connectionId)}>Disconnect</Button>}
        </span>
      )}
      {editing === "name" && <RenameAgent agent={agent} onDone={changed} onCancel={stopEditing} />}
      {editing === "avatar" && <AvatarPicker title={`Pick ${agent.name}'s avatar`} choices={agentChoices()} current={agent.avatar} onSave={pickAvatar} onClose={stopEditing} />}
    </li>
  );
}
