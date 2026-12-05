import { AuthLayout } from "../../account/AuthLayout";
import { Button } from "../../ui/Button";
import { forgetInvite } from "./pendingInvite";

export function BrokenInvite({ onSignIn, onSignUp }: { onSignIn: () => void; onSignUp: () => void }) {
  const leaveWith = (next: () => void) => () => {
    forgetInvite();
    next();
  };
  return (
    <AuthLayout title="This invite link isn't working">
      <p className="muted">Invite links last 7 days, and the person who sent it can stop it sooner. Ask them for a new link.</p>
      <div className="toolbar">
        <Button isStrong onClick={leaveWith(onSignIn)}>Sign in</Button>
        <Button onClick={leaveWith(onSignUp)}>Make an account</Button>
      </div>
    </AuthLayout>
  );
}
