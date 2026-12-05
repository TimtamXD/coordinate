import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";
import { inviteMessage } from "./invite/inviteMessage";
import { spacedJoinCode } from "./joinCodeText";

interface JoinCodeProps {
  code: string;
  householdName: string;
}

export function JoinCode({ code, householdName }: JoinCodeProps) {
  const message = inviteMessage({ householdName, joinCode: code, origin: window.location.origin });
  const canShare = typeof navigator.share === "function";
  const share = () => navigator.share({ text: message }).catch(() => undefined);
  return (
    <>
      <span className="code mono" aria-label="Join code">{spacedJoinCode(code)}</span>
      <div className="toolbar">
        {canShare && <Button isStrong onClick={share}>Share invite</Button>}
        <CopyButton label="Copy invite" text={message} />
        <CopyButton label="Copy code" text={code} />
      </div>
    </>
  );
}
