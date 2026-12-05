import { useState } from "react";
import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { AuthLayout } from "../account/AuthLayout";
import { Button } from "../ui/Button";
import { Row } from "../ui/Row";
import { ClaimHomeFromBefore } from "./ClaimHomeFromBefore";
import { JoinHousehold } from "./JoinHousehold";
import { StartHousehold } from "./StartHousehold";

type Choice = "choosing" | "start" | "join";

interface WhereYouLiveProps {
  yourName: string;
  onOpen: (householdId: string) => void;
  onSignOut: () => void;
  onBack?: () => void;
}

export function WhereYouLive({ yourName, onOpen, onSignOut, onBack }: WhereYouLiveProps) {
  const [choice, setChoice] = useState<Choice>("choosing");
  const status = useResource(household.status);
  const homeFromBefore = status.value?.home_from_before_accounts;
  if (choice === "start") return <StartHousehold onBack={() => setChoice("choosing")} onOpen={onOpen} />;
  if (choice === "join") return <JoinHousehold onBack={() => setChoice("choosing")} onOpen={onOpen} />;
  return (
    <AuthLayout title={`Hi ${yourName}. Where do you live?`}>
      {homeFromBefore && <ClaimHomeFromBefore home={homeFromBefore} onOpen={onOpen} />}
      <Row end={<Button isStrong onClick={() => setChoice("start")}>Start</Button>}>
        <strong>Start a household</strong> You'll be its owner and get a code to share.
      </Row>
      <Row end={<Button isStrong onClick={() => setChoice("join")}>Join</Button>}>
        <strong>Join with a code</strong> Someone in your home gives you an 8-digit code.
      </Row>
      <div className="toolbar">
        {onBack && <Button onClick={onBack}>Back</Button>}
        <Button onClick={onSignOut}>Sign out</Button>
      </div>
    </AuthLayout>
  );
}
