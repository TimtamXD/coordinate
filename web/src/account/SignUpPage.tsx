import { account } from "../api/account";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { TextLink } from "../ui/TextLink";
import { useSubmit } from "../ui/useSubmit";
import { InvitedNote } from "../households/invite/InvitedNote";
import { AuthLayout } from "./AuthLayout";
import type { AuthScreen } from "./authScreens.types";

const SHORTEST_PASSWORD = 12;

interface SignUpPageProps {
  onRecoveryCode: (recoveryCode: string) => void;
  onOpen: (screen: AuthScreen) => void;
}

export function SignUpPage({ onRecoveryCode, onOpen }: SignUpPageProps) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const made = await account.signUp(String(form.get("name")), String(form.get("email")), String(form.get("password")));
    onRecoveryCode(made.recovery_code);
  });
  return (
    <AuthLayout title="Make your Coordinate account">
      <InvitedNote />
      <form className="form" onSubmit={submit}>
        <Field label="Your name" name="name" autoComplete="name" required />
        <Field label="Email" name="email" type="email" autoComplete="email" required />
        <Field label="Password" name="password" type="password" autoComplete="new-password" minLength={SHORTEST_PASSWORD} required />
        <p className="muted">At least 12 characters. Use one you don't use anywhere else.</p>
        <Button type="submit" isStrong disabled={isBusy}>Create account</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      <p className="muted">
        Already have an account? <TextLink onOpen={() => onOpen("sign-in")}>Sign in</TextLink>
      </p>
    </AuthLayout>
  );
}
