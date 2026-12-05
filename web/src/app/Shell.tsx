import type { ReactElement } from "react";
import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { ChoresPage } from "../chores/ChoresPage";
import { FeedbackPage } from "../feedback/FeedbackPage";
import { FridgePage } from "../fridge/FridgePage";
import { HomePage } from "../home/HomePage";
import { placeForPath } from "../navigation/places";
import { useCurrentPath } from "../navigation/useCurrentPath";
import { PeoplePage } from "../people/PeoplePage";
import { ProblemBanner } from "./ProblemBanner";
import { Sidebar } from "./Sidebar";

const PAGES: Record<string, () => ReactElement> = {
  "/": HomePage,
  "/chores": ChoresPage,
  "/fridge": FridgePage,
  "/people": PeoplePage,
  "/feedback": FeedbackPage,
};

export function Shell({ homeName }: { homeName: string }) {
  const place = placeForPath(useCurrentPath());
  const members = useResource(household.members, place.path);
  const CurrentPage = PAGES[place.path];
  return (
    <div className="shell">
      <Sidebar homeName={homeName} currentPath={place.path} members={members.value ?? []} />
      <main className="page">
        <ProblemBanner />
        <CurrentPage />
      </main>
    </div>
  );
}
