import { TodayBillingNotice } from "../billing/TodayBillingNotice";
import { StreakPanel } from "../games/StreakPanel";
import { useProgress } from "../games/useProgress";
import { useProgressNews } from "../games/useProgressNews";
import { TodayPings } from "../notifications/TodayPings";
import { HouseDoodle } from "../ui/Icons";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { PageHeader } from "../ui/PageHeader";
import { longDate } from "../time/formatting";
import { AgentInbox } from "./AgentInbox";
import { greeting } from "./greeting";
import { ServerRegionAdvice } from "./ServerRegionAdvice";
import { HomeTiles } from "./HomeTiles";
import { TodaysChores } from "./TodaysChores";
import { UseSoon } from "./UseSoon";
import { useHomeData } from "./useHomeData";
import { WhatChanged } from "./WhatChanged";

export function HomePage() {
  const { today, loaded, isLoading, reload } = useHomeData();
  const names = loaded?.members.map((member) => member.name) ?? [];
  const latestChange = loaded?.activity[0];
  const progress = useProgress(`${latestChange?.id ?? ""}:${latestChange?.undone_at ?? ""}`);
  useProgressNews(progress.value);
  return (
    <>
      <PageHeader kicker={longDate(today)} title={greeting(new Date().getHours(), names)} art={<HouseDoodle />} />
      <TodayBillingNotice />
      <TodayPings />
      <ServerRegionAdvice />
      {isLoading && <LoadingPlaceholder label="Loading your home" tiles={4} panels={4} />}
      {loaded && (
        <>
          <HomeTiles home={loaded} />
          <div className="panels">
            <AgentInbox notes={loaded.notes} />
            <TodaysChores chores={loaded.todaysChores} members={loaded.members} onChange={reload} />
            {progress.value?.games_shown && <StreakPanel progress={progress.value} />}
            <UseSoon items={loaded.attention} today={today} />
            <WhatChanged activity={loaded.activity} onChange={reload} />
          </div>
        </>
      )}
    </>
  );
}
