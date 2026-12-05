import { useEffect } from "react";
import { household } from "../api/household";
import type { TunnelStatus } from "../api/household.types";
import { useResource } from "../api/useResource";
import { PageHeader } from "../ui/PageHeader";
import { CalendarsAndApps } from "./CalendarsAndApps";
import { ConnectAgent } from "./ConnectAgent";
import { PeoplePanel } from "./PeoplePanel";

const TUNNEL_CHECK_MILLISECONDS = 3000;

export function PeoplePage() {
  const members = useResource(household.members);
  const me = useResource(household.me);
  const status = useResource(household.status);
  const tunnel: TunnelStatus = status.value?.tunnel ?? { state: "off" };
  useEffect(() => {
    if (tunnel.state !== "opening") return;
    const checking = window.setInterval(status.reload, TUNNEL_CHECK_MILLISECONDS);
    return () => window.clearInterval(checking);
  }, [tunnel.state, status.reload]);
  return (
    <>
      <PageHeader kicker="Settings" title="People & agents" />
      <PeoplePanel members={members.value ?? []} onInvited={members.reload} />
      <ConnectAgent tunnel={tunnel} />
      <CalendarsAndApps me={me.value} />
    </>
  );
}
