import { account } from "../api/account";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { TextLink } from "../ui/TextLink";
import { useSubmit } from "../ui/useSubmit";
import { AuthLayout } from "./AuthLayout";
import type { AuthScreen } from "./authScreens.types";

interface ResetPasswordPageProps {
  onRecoveryCode: (recoveryCode: string) => void;
  onOpen: (screen: AuthScreen) => void;
}

export function ResetPasswordPage({ onRecoveryCode, onOpen }: ResetPasswordPageProps) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const reset = await account.resetPassword(String(form.get("email")), String(form.get("recovery")), String(form.get("password")));
    onRecoveryCode(reset.recovery_code);
  });
  return (
    <AuthLayout title="Reset your password">
      <form className="form" onSubmit={submit}>
        <Field label="Email" name="email" type="email" autoComplete="email" required />
        <Field label="Recovery code" name="recovery" autoComplete="off" required />
        <Field label="New password" name="password" type="password" autoComplete="new-password" required />
        <p className="muted">At least 12 characters. Every other device gets signed out.</p>
        <Button type="submit" isStrong disabled={isBusy}>Reset password</Button>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      <p className="muted">
        <TextLink onOpen={() => onOpen("sign-in")}>Back to sign in</TextLink>
      </p>
    </AuthLayout>
  );
}
