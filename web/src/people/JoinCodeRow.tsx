import { useState } from "react";
import { households } from "../api/account";
import { JoinCode } from "../households/JoinCode";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { Row } from "../ui/Row";

export function JoinCodeRow({ householdName }: { householdName: string }) {
  const [isAsking, setIsAsking] = useState(false);
  const [freshCode, setFreshCode] = useState<string | null>(null);
  const makeNewCode = async () => {
    setFreshCode((await households.newJoinCode()).join_code);
    setIsAsking(false);
  };
  return (
    <>
      <Row end={<Button onClick={() => setIsAsking(true)}>New code…</Button>}>
        Join code: shown once when made, works for 7 days.
      </Row>
      {freshCode && <JoinCode code={freshCode} householdName={householdName} />}
      {isAsking && (
        <Dialog title="Make a new join code?">
          <p>The old code stops working straight away. People already in {householdName} stay in.</p>
          <div className="toolbar">
            <Button isStrong onClick={makeNewCode}>Make new code</Button>
            <Button onClick={() => setIsAsking(false)}>Cancel</Button>
          </div>
        </Dialog>
      )}
    </>
  );
}
