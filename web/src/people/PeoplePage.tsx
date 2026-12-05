import { useEffect } from "react";
import { household } from "../api/household";
import type { TunnelStatus } from "../api/household.types";
import { useResource } from "../api/useResource";
import { BackupsPanel } from "../backup/BackupsPanel";
import { StickerBook } from "../games/StickerBook";
import { useProgress } from "../games/useProgress";
import { PageHeader } from "../ui/PageHeader";
import { AgentsPanel } from "./AgentsPanel";
import { CalendarsAndApps } from "./CalendarsAndApps";
import { ConnectAgent } from "./ConnectAgent";
import { HouseholdPeople } from "./HouseholdPeople";
import { useScrollToLinkedSection } from "../navigation/useScrollToLinkedSection";
import { YourAccount } from "./YourAccount";

const TUNNEL_CHECK_MILLISECONDS = 3000;

export function PeoplePage() {
  const members = useResource(household.members);
  const me = useResource(household.me);
  const status = useResource(household.status);
  const progress = useProgress();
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
      {progress.value?.games_shown && <StickerBook stickers={progress.value.stickers} />}
      <ConnectAgent tunnel={tunnel} hosting={status.value?.hosting ?? "home"} />
      <CalendarsAndApps me={me.value} />
      {me.value && <BackupsPanel isOwner={me.value.role === "owner"} hosting={status.value?.hosting ?? "home"} />}
      <YourAccount />
    </>
  );
}
