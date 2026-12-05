import { useState } from "react";
import { pendingInvite } from "../households/invite/pendingInvite";
import type { AuthScreen } from "./authScreens.types";
import { RecoveryCodePage } from "./RecoveryCodePage";
import { ResetPasswordPage } from "./ResetPasswordPage";
import { SignInPage } from "./SignInPage";
import { SignUpPage } from "./SignUpPage";

interface ShownCode {
  recoveryCode: string;
  isNew: boolean;
}

export function SignedOutApp({ onSignedIn }: { onSignedIn: () => void }) {
  const [screen, setScreen] = useState<AuthScreen>(() => (pendingInvite() ? "sign-up" : "sign-in"));
  const [shownCode, setShownCode] = useState<ShownCode | null>(null);
  if (shownCode) return <RecoveryCodePage {...shownCode} onSaved={onSignedIn} />;
  switch (screen) {
    case "sign-up":
      return <SignUpPage onOpen={setScreen} onRecoveryCode={(recoveryCode) => setShownCode({ recoveryCode, isNew: false })} />;
    case "reset":
      return <ResetPasswordPage onOpen={setScreen} onRecoveryCode={(recoveryCode) => setShownCode({ recoveryCode, isNew: true })} />;
    default:
      return <SignInPage onOpen={setScreen} onSignedIn={onSignedIn} />;
  }
}
