import { useState } from "react";
import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { useHouseholdChanges } from "../quickAdd/QuickAddProvider";
import { localToday, mondayOf, shiftWeek, weekDays } from "../time/formatting";
import { Button } from "../ui/Button";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { TeamGoalPanel } from "../games/TeamGoalPanel";
import { useProgress } from "../games/useProgress";
import { FairShare } from "./FairShare";
import { NewChoreForm } from "./NewChoreForm";
import { NotPlanned } from "./NotPlanned";
import { buildWeekGrid } from "./weekGrid";
import { WeekTable } from "./WeekTable";
import { ChoreDayCards } from "./ChoreDayCards";
import { AddButton } from "../ui/AddButton";

async function loadWeek(monday: string) {
  const days = weekDays(monday);
  const [chores, members] = await Promise.all([household.chores(days[0], days[6]), household.members()]);
  return buildWeekGrid(chores, members, monday);
}

export function ChoresPage() {
  const today = localToday();
  const [monday, setMonday] = useState(mondayOf(today));
  const [isAdding, setIsAdding] = useState(false);
  const changes = useHouseholdChanges();
  const week = useResource(() => loadWeek(monday), `${monday}:${changes}`);
  const members = useResource(household.members);
  const progress = useProgress();
  const added = () => {
    setIsAdding(false);
    week.reload();
  };
  return (
    <>
      <PageHeader kicker={`Week of ${monday}`} title="Chores" />
      <div className="toolbar">
        <Button aria-label="Previous week" onClick={() => setMonday(shiftWeek(monday, -1))}>‹</Button>
        <Button onClick={() => setMonday(mondayOf(today))}>This week</Button>
        <Button aria-label="Next week" onClick={() => setMonday(shiftWeek(monday, 1))}>›</Button>
        <span className="spacer" />
        <AddButton label="New chore" onClick={() => setIsAdding(!isAdding)} />
      </div>
      {isAdding && <NewChoreForm members={members.value ?? []} onAdded={added} onCancel={() => setIsAdding(false)} />}
      {week.isLoading && <LoadingPlaceholder label="Loading chores" rows={4} />}
      {week.value?.isEmpty && <EmptyNote>No chores yet. Add one, or ask your agent: “Split the weekly chores between us.”</EmptyNote>}
      {week.value && <WeekTable grid={week.value} today={today} />}
      {week.value && <ChoreDayCards grid={week.value} today={today} />}
      {week.value && (
        <div className="panels">
          <NotPlanned chores={week.value.notPlanned} />
          <FairShare grid={week.value} />
          {progress.value?.games_shown && <TeamGoalPanel goal={progress.value.team_goal} onChanged={progress.reload} />}
        </div>
      )}
    </>
  );
}
