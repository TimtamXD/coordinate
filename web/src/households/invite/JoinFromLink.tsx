import { AuthLayout } from "../../account/AuthLayout";
import { households } from "../../api/account";
import type { JoinedHousehold } from "../../api/account.types";
import { Button } from "../../ui/Button";
import { ProblemNote } from "../../ui/Note";
import { useSubmit } from "../../ui/useSubmit";
import { BrokenInvite } from "./BrokenInvite";
import { forgetInvite } from "./pendingInvite";
import { invitedLine, useInvitePreview } from "./useInvitePreview";

interface JoinFromLinkProps {
  token: string;
  yourName: string;
  onJoined: (joined: JoinedHousehold) => void;
  onNotNow: () => void;
}

export function JoinFromLink({ token, yourName, onJoined, onNotNow }: JoinFromLinkProps) {
  const { preview, isBroken } = useInvitePreview(token);
  const { submit, problem, isBusy } = useSubmit(async () => {
    const joined = await households.join(token);
    forgetInvite();
    onJoined(joined);
  });
  if (isBroken) return <BrokenInvite onSignIn={onNotNow} onSignUp={onNotNow} />;
  if (!preview) return null;
  const name = preview.household_name;
  return (
    <AuthLayout title={`Join ${name}?`}>
      <p className="muted">{invitedLine(preview)} You're signed in as {yourName}.</p>
      <form className="form" onSubmit={submit}>
        <Button type="submit" isStrong className="button-wide" disabled={isBusy}>Join {name}</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      <Button onClick={onNotNow}>Not now</Button>
    </AuthLayout>
  );
}
