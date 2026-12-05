import { useEffect } from "react";
import { household } from "../api/household";
import type { TunnelStatus } from "../api/household.types";
import { useResource } from "../api/useResource";
import { PageHeader } from "../ui/PageHeader";
import { CalendarsAndApps } from "./CalendarsAndApps";
import { AgentsPanel } from "./AgentsPanel";
import { ConnectAgent } from "./ConnectAgent";
import { HouseholdPeople } from "./HouseholdPeople";
import { useScrollToLinkedSection } from "../navigation/useScrollToLinkedSection";
import { YourAccount } from "./YourAccount";

const TUNNEL_CHECK_MILLISECONDS = 3000;

export function PeoplePage() {
  const members = useResource(household.members);
  const me = useResource(household.me);
  const status = useResource(household.status);
  const tunnel: TunnelStatus = status.value?.tunnel ?? { state: "off" };
  useScrollToLinkedSection(Boolean(me.value && members.value && status.value));
  useEffect(() => {
    if (tunnel.state !== "opening") return;
    const checking = window.setInterval(status.reload, TUNNEL_CHECK_MILLISECONDS);
    return () => window.clearInterval(checking);
  }, [tunnel.state, status.reload]);
  return (
    <>
      <PageHeader kicker="Settings" title="People & agents" />
      <HouseholdPeople people={members.value ?? []} me={me.value} onPeopleChanged={members.reload} />
      <AgentsPanel />
      <ConnectAgent tunnel={tunnel} hosting={status.value?.hosting ?? "home"} />
      <CalendarsAndApps me={me.value} />
      <YourAccount />
    </>
  );
}
