import { useState } from "react";
import { account } from "../api/account";
import { InvitedNote } from "../households/invite/InvitedNote";
import type { InvitePreview } from "../api/account.types";
import { BrokenInvite } from "../households/invite/BrokenInvite";
import { pendingInvite } from "../households/invite/pendingInvite";
import { useInvitePreview } from "../households/invite/useInvitePreview";
import { joinFromInvite, startHouseholdNamed } from "../onboarding/welcome";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { TextLink } from "../ui/TextLink";
import { useSubmit } from "../ui/useSubmit";
import { AuthLayout } from "./AuthLayout";
import type { AuthScreen } from "./authScreens.types";

const SHORTEST_PASSWORD = 12;
const TERMS_ADDRESS = "https://github.com/timmytamz/coordinate/blob/main/TERMS.md";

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

function pageTitle(invite: string | null, preview: InvitePreview | null): string {
  if (preview) return `Join ${preview.household_name}`;
  return invite ? "Join your household" : "Set up Coordinate";
}

export function SignUpPage({ onRecoveryCode, onOpen }: SignUpPageProps) {
  const [invite, setInvite] = useState(pendingInvite);
  const { preview, isBroken } = useInvitePreview(invite);
  const [householdName, setHouseholdName] = useState("");
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const made = await account.signUp(String(form.get("name")), String(form.get("email")), String(form.get("password")));
    await settleIn(invite, householdName);
    onRecoveryCode(made.recovery_code);
  });
  if (isBroken) return <BrokenInvite onSignIn={() => onOpen("sign-in")} onSignUp={() => setInvite(null)} />;
  return (
    <AuthLayout title={pageTitle(invite, preview)}>
      <InvitedNote preview={preview} />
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
        Free for you and your household. Not for resale or paid services. See the <a href={TERMS_ADDRESS} target="_blank" rel="noreferrer">terms</a>.
      </p>
      <p className="muted">
        Already have an account? <TextLink onOpen={() => onOpen("sign-in")}>Sign in</TextLink>
      </p>
    </AuthLayout>
  );
}
