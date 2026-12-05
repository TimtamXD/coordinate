import { useState } from "react";
import { AuthLayout } from "../account/AuthLayout";
import { JoinCode } from "../households/JoinCode";
import { AppSteps } from "../people/AppSteps";
import { Button } from "../ui/Button";
import type { Welcome } from "./welcome.types";

interface WelcomeStepsProps {
  welcome: Welcome;
  onDone: () => void;
}

export function WelcomeSteps({ welcome, onDone }: WelcomeStepsProps) {
  const [isInviting, setIsInviting] = useState(false);
  const { joinCode, householdName } = welcome;
  if (isInviting && joinCode) {
    return (
      <AuthLayout title="Invite the people you live with">
        <JoinCode code={joinCode} householdName={householdName} />
        <p className="muted">Works for 7 days. Make a new one any time from People & agents.</p>
        <Button isStrong onClick={onDone}>Go to {householdName}</Button>
      </AuthLayout>
    );
  }
  return (
    <AuthLayout title="Connect your AI">
      <AppSteps origin={window.location.origin} />
      <p className="muted">You'll find this again any time on People & agents.</p>
      <div className="toolbar">
        {joinCode && <Button isStrong onClick={() => setIsInviting(true)}>Next</Button>}
        <Button onClick={joinCode ? () => setIsInviting(true) : onDone}>Skip for now</Button>
      </div>
    </AuthLayout>
  );
}
