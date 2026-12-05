import { useState } from "react";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";
import { AuthLayout } from "./AuthLayout";

interface RecoveryCodePageProps {
  recoveryCode: string;
  isNew: boolean;
  onSaved: () => void;
}

export function RecoveryCodePage({ recoveryCode, isNew, onSaved }: RecoveryCodePageProps) {
  const [isSaved, setIsSaved] = useState(false);
  return (
    <AuthLayout title={isNew ? "Save your new recovery code" : "Save your recovery code"}>
      <p className="muted">If you forget your password, this code is the only way back in. Coordinate can't see or resend it.</p>
      <pre className="code" aria-label="Recovery code">{recoveryCode}</pre>
      <CopyButton label="Copy" text={recoveryCode} />
      <label className="check">
        <input type="checkbox" checked={isSaved} onChange={(event) => setIsSaved(event.target.checked)} />
        I've saved it somewhere safe
      </label>
      <Button isStrong disabled={!isSaved} onClick={onSaved}>Continue</Button>
      {!isSaved && <p className="muted">Tick the box once you've saved your code.</p>}
    </AuthLayout>
  );
}
