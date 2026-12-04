import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { PageHeader } from "../ui/PageHeader";
import { CalendarsAndApps } from "./CalendarsAndApps";
import { ConnectAgent } from "./ConnectAgent";
import { PeoplePanel } from "./PeoplePanel";

export function PeoplePage() {
  const members = useResource(household.members);
  const me = useResource(household.me);
  return (
    <>
      <PageHeader kicker="Settings" title="People & agents" />
      <PeoplePanel members={members.value ?? []} onInvited={members.reload} />
      <ConnectAgent />
      <CalendarsAndApps me={me.value} />
    </>
  );
}
