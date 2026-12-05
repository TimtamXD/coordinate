import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { PageHeader } from "../ui/PageHeader";
import { CalendarsAndApps } from "./CalendarsAndApps";
import { ConnectAgent } from "./ConnectAgent";
import { ConnectGrok } from "./ConnectGrok";
import { PeoplePanel } from "./PeoplePanel";

export function PeoplePage() {
  const members = useResource(household.members);
  const me = useResource(household.me);
  const status = useResource(household.status);
  return (
    <>
      <PageHeader kicker="Settings" title="People & agents" />
      <PeoplePanel members={members.value ?? []} onInvited={members.reload} />
      <ConnectAgent />
      <ConnectGrok publicAddress={status.value?.public_address ?? null} />
      <CalendarsAndApps me={me.value} />
    </>
  );
}
