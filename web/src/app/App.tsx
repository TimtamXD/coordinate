import { useEffect, useState } from "react";
import { account } from "../api/account";
import type { AccountOverview } from "../api/account.types";
import { onProblem } from "../api/problems";
import { SignedOutApp } from "../account/SignedOutApp";
import { AllowAppPage } from "../apps/AllowAppPage";
import { appSignInRequest } from "../apps/appSignInRequest";
import { forgetHouseholdChoice } from "../session/householdChoice";
import { CelebrationProvider } from "../motion/CelebrationProvider";
import { ToastProvider } from "../ui/Toast";
import { SignedInApp } from "./SignedInApp";
import { StartingUp } from "./StartingUp";

const NOT_LOADED_YET = undefined;

export function App() {
  const [version, setVersion] = useState(0);
  const [overview, setOverview] = useState<AccountOverview | null | undefined>(NOT_LOADED_YET);
  const refresh = () => setVersion((current) => current + 1);
  useEffect(() => {
    account.overview().then(setOverview, () => setOverview(null));
  }, [version]);
  useEffect(() => onProblem((problem) => problem.kind === "signed_out" && setOverview(null)), []);
  const signOut = async () => {
    await account.signOut().catch(() => undefined);
    forgetHouseholdChoice();
    refresh();
  };
  if (overview === NOT_LOADED_YET) return <StartingUp />;
  const appSignIn = appSignInRequest();
  const canAllow = overview && (overview.households.length > 0 || appSignIn?.inviteToken);
  if (overview && appSignIn && canAllow) return <AllowAppPage signIn={appSignIn} households={overview.households} />;
  return (
    <ToastProvider>
      <CelebrationProvider>
        {overview ? <SignedInApp overview={overview} onChanged={refresh} onSignOut={signOut} /> : <SignedOutApp onSignedIn={refresh} />}
      </CelebrationProvider>
    </ToastProvider>
  );
}
