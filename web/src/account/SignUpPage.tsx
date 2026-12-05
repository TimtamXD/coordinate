import { useState } from "react";
import { account } from "../api/account";
import { InvitedNote } from "../households/invite/InvitedNote";
import { pendingInvite } from "../households/invite/pendingInvite";
import { joinFromInvite, startHouseholdNamed } from "../onboarding/welcome";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { TextLink } from "../ui/TextLink";
import { useSubmit } from "../ui/useSubmit";
import { AuthLayout } from "./AuthLayout";
import type { AuthScreen } from "./authScreens.types";

const SHORTEST_PASSWORD = 12;

interface SignUpPageProps {
  onRecoveryCode: (recoveryCode: string) => void;
  onOpen: (screen: AuthScreen) => void;
}

function createLabel(invite: string | null, householdName: string): string {
  if (invite) return "Create account and join";
  return householdName.trim() ? "Create account and household" : "Create account";
}

async function settleIn(invite: string | null, householdName: string): Promise<void> {
  if (invite) await joinFromInvite(invite).catch(() => undefined);
  else if (householdName.trim()) await startHouseholdNamed(householdName.trim());
}

export function SignUpPage({ onRecoveryCode, onOpen }: SignUpPageProps) {
  const invite = pendingInvite();
  const [householdName, setHouseholdName] = useState("");
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const made = await account.signUp(String(form.get("name")), String(form.get("email")), String(form.get("password")));
    await settleIn(invite, householdName);
    onRecoveryCode(made.recovery_code);
  });
  return (
    <AuthLayout title={invite ? "Join your household" : "Set up Coordinate"}>
      <InvitedNote />
      <form className="form" onSubmit={submit}>
        <Field label="Your name" name="name" autoComplete="name" required />
        <Field label="Email" name="email" type="email" autoComplete="email" required />
        <Field label="Password" name="password" type="password" autoComplete="new-password" minLength={SHORTEST_PASSWORD} required />
        <p className="muted">At least 12 characters. Use one you don't use anywhere else.</p>
        {!invite && <Field label="Name your household" name="household" placeholder="Our place" value={householdName} onChange={(event) => setHouseholdName(event.target.value)} />}
        {!invite && <p className="muted">You can invite people next. Leave it blank to join someone else's.</p>}
        <Button type="submit" isStrong disabled={isBusy}>{createLabel(invite, householdName)}</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      <p className="muted">
        Already have an account? <TextLink onOpen={() => onOpen("sign-in")}>Sign in</TextLink>
      </p>
    </AuthLayout>
  );
}
