import { agents } from "../api/agents";
import { useResource } from "../api/useResource";
import { useAvatarBook } from "../avatars/avatarBook";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { AgentRow } from "./AgentRow";

export function AgentsPanel() {
  const listed = useResource(agents.list);
  const household = listed.value ?? [];
  const book = useAvatarBook();
  const changed = () => {
    listed.reload();
    book.reload();
  };
  return (
    <Panel title="AI agents" tone="cream" count={household.length}>
      {listed.isLoading && <LoadingPlaceholder label="Looking for agents" rows={2} />}
      {listed.value && household.length === 0 && <EmptyNote>No AI agents yet. Connect one in Connect your AI agent below.</EmptyNote>}
      {household.length > 0 && (
        <ul className="rows" aria-label="AI agents">
          {household.map((agent) => <AgentRow key={`${agent.member_id}-${agent.connection_id ?? agent.given_name}`} agent={agent} onChanged={changed} />)}
        </ul>
      )}
    </Panel>
  );
}
