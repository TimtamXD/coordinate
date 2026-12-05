import { useCallback, type ReactNode } from "react";
import { agents as agentsApi } from "../api/agents";
import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { AvatarBookContext } from "./avatarBook";

export function AvatarBookProvider({ children, reloadWhen }: { children: ReactNode; reloadWhen: string }) {
  const people = useResource(household.members, reloadWhen);
  const agents = useResource(agentsApi.list, reloadWhen);
  const { reload: reloadPeople } = people;
  const { reload: reloadAgents } = agents;
  const reload = useCallback(() => {
    reloadPeople();
    reloadAgents();
  }, [reloadPeople, reloadAgents]);
  return (
    <AvatarBookContext.Provider value={{ people: people.value ?? [], agents: agents.value ?? [], reload }}>
      {children}
    </AvatarBookContext.Provider>
  );
}
