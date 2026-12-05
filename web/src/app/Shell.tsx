import type { ReactElement } from "react";
import { BillingPage } from "../billing/BillingPage";
import { ChoresPage } from "../chores/ChoresPage";
import { FeedbackPage } from "../feedback/FeedbackPage";
import { FridgePage } from "../fridge/FridgePage";
import { HomePage } from "../home/HomePage";
import { placeForPath } from "../navigation/places";
import { useCurrentPath } from "../navigation/useCurrentPath";
import { InboxBell } from "../notifications/InboxBell";
import { InboxPage } from "../notifications/InboxPage";
import { NotificationsPage } from "../notifications/NotificationsPage";
import { PeoplePage } from "../people/PeoplePage";
import { HouseholdSwitcher } from "../households/HouseholdSwitcher";
import { AvatarBookProvider } from "../avatars/AvatarBookProvider";
import { QuickAddProvider } from "../quickAdd/QuickAddProvider";
import { QuickAddSheetWhenOpen } from "../quickAdd/QuickAddSheetWhenOpen";
import { AccountButton } from "./AccountButton";
import { HouseholdContext } from "./householdContext";
import type { ShellProps } from "./shell.types";
import { ProblemBanner } from "./ProblemBanner";
import { Sidebar } from "./Sidebar";
import { TabBar } from "./TabBar";

const PAGES: Record<string, () => ReactElement> = {
  "/": HomePage,
  "/chores": ChoresPage,
  "/fridge": FridgePage,
  "/people": PeoplePage,
  "/feedback": FeedbackPage,
  "/notifications": NotificationsPage,
  "/inbox": InboxPage,
  "/billing": BillingPage,
};

export function Shell({ overview, current, onSwitch, onChooseAnother, onChanged, onSignOut }: ShellProps) {
  const place = placeForPath(useCurrentPath());
  const CurrentPage = PAGES[place.path];
  const accountButton = (className: string, showsName: boolean) => (
    <AccountButton className={className} showsName={showsName} onSwitch={onSwitch} onChooseAnother={onChooseAnother} />
  );
  return (
    <HouseholdContext.Provider value={{ overview, current, onChanged, onSignOut }}>
      <AvatarBookProvider reloadWhen={place.path}>
      <QuickAddProvider>
      <div className="shell">
        <Sidebar currentPath={place.path} footer={accountButton("account-wide", true)}>
          <HouseholdSwitcher households={overview.households} current={current} onSwitch={onSwitch} onChooseAnother={onChooseAnother} />
        </Sidebar>
        <main className="page">
          <InboxBell currentPath={place.path} />
          {accountButton("account-phone only-phone", false)}
          <ProblemBanner />
          <CurrentPage />
        </main>
        <TabBar currentPath={place.path} />
        <QuickAddSheetWhenOpen currentPath={place.path} />
      </div>
      </QuickAddProvider>
      </AvatarBookProvider>
    </HouseholdContext.Provider>
  );
}
