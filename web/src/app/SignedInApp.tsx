import { useEffect, useState } from "react";
import type { AccountOverview } from "../api/account.types";
import { onProblem } from "../api/problems";
import { JoinHousehold } from "../households/JoinHousehold";
import { forgetInvite, pendingInvite } from "../households/invite/pendingInvite";
import { NoLongerIn } from "../households/NoLongerIn";
import { forgetWelcome, pendingWelcome } from "../onboarding/welcome";
import { WelcomeSteps } from "../onboarding/WelcomeSteps";
import { WhereYouLive } from "../households/WhereYouLive";
import { chooseHousehold, chosenHouseholdId } from "../session/householdChoice";
import { Shell } from "./Shell";

interface SignedInAppProps {
  overview: AccountOverview;
  onChanged: () => void;
  onSignOut: () => void;
}

function currentHousehold(overview: AccountOverview) {
  const chosen = overview.households.find((summary) => summary.id === chosenHouseholdId());
  return chosen ?? overview.households[0] ?? null;
}

export function SignedInApp({ overview, onChanged, onSignOut }: SignedInAppProps) {
  const [isChoosingAnother, setIsChoosingAnother] = useState(false);
  const [lostHousehold, setLostHousehold] = useState<string | null>(null);
  const [invitedCode, setInvitedCode] = useState(pendingInvite);
  const [welcome, setWelcome] = useState(pendingWelcome);
  const current = currentHousehold(overview);
  const currentId = current?.id;
  useEffect(() => {
    if (currentId && chosenHouseholdId() !== currentId) chooseHousehold(currentId);
  }, [currentId]);
  useEffect(() => onProblem((problem) => problem.kind === "not_in_household" && setLostHousehold(current?.name ?? "that household")), [current?.name]);
  const open = (householdId: string) => {
    chooseHousehold(householdId);
    setIsChoosingAnother(false);
    onChanged();
  };
  if (lostHousehold) {
    return <NoLongerIn householdName={lostHousehold} onContinue={() => { setLostHousehold(null); onChanged(); }} />;
  }
  if (welcome) {
    const finishWelcome = () => { forgetWelcome(); setWelcome(null); open(welcome.householdId); };
    return <WelcomeSteps welcome={welcome} onDone={finishWelcome} />;
  }
  if (invitedCode) {
    const declineInvite = () => { forgetInvite(); setInvitedCode(null); };
    return <JoinHousehold invitedCode={invitedCode} yourName={overview.name} onBack={declineInvite} onOpen={(householdId) => { setInvitedCode(null); open(householdId); }} />;
  }
  if (!current || isChoosingAnother) {
    return <WhereYouLive yourName={overview.name} onOpen={open} onSignOut={onSignOut} onBack={current ? () => setIsChoosingAnother(false) : undefined} />;
  }
  return (
    <Shell
      key={current.id}
      overview={overview}
      current={current}
      onSwitch={open}
      onChooseAnother={() => setIsChoosingAnother(true)}
      onChanged={onChanged}
      onSignOut={onSignOut}
    />
  );
}
