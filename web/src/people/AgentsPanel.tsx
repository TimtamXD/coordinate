import { useState } from "react";
import { avatarsApi } from "../api/avatars";
import type { AgentLook } from "../api/household.types";
import { Avatar } from "../avatars/Avatar";
import { useAvatarBook } from "../avatars/avatarBook";
import { agentChoices } from "../avatars/avatarChoices";
import { AvatarPicker } from "../avatars/AvatarPicker";
import { Button } from "../ui/Button";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";

function AgentRow({ agent, onChanged }: { agent: AgentLook; onChanged: () => void }) {
  const [isPicking, setIsPicking] = useState(false);
  const pick = async (avatar: string) => {
    await avatarsApi.pickForAgent(agent.name, avatar);
    onChanged();
  };
  return (
    <>
      <Row end={<Button aria-label={`Change ${agent.name}'s avatar`} onClick={() => setIsPicking(true)}>Change avatar</Button>}>
        <span className="row-who">
          <Avatar look={{ kind: "agent", avatar: agent.avatar }} label={`${agent.name}'s avatar, ${agent.avatar}`} />
          {agent.name}
        </span>
      </Row>
      {isPicking && <AvatarPicker title={`Pick ${agent.name}'s avatar`} choices={agentChoices()} current={agent.avatar} onSave={pick} onClose={() => setIsPicking(false)} />}
    </>
  );
}

export function AgentsPanel() {
  const { agents, reload } = useAvatarBook();
  return (
    <Panel title="Agents" tone="pink" count={agents.length}>
      {agents.length === 0 && <EmptyNote>Agents show here, each with its own robot avatar, once one connects or makes a change.</EmptyNote>}
      {agents.map((agent) => <AgentRow key={agent.name} agent={agent} onChanged={reload} />)}
    </Panel>
  );
}
