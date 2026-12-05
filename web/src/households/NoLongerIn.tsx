import { AuthLayout } from "../account/AuthLayout";
import { Button } from "../ui/Button";

export function NoLongerIn({ householdName, onContinue }: { householdName: string; onContinue: () => void }) {
  return (
    <AuthLayout title={`You're no longer in ${householdName}`}>
      <p className="muted">An owner removed you, or the household was deleted.</p>
      <Button isStrong onClick={onContinue}>See your households</Button>
    </AuthLayout>
  );
}
