import { CopyButton } from "../ui/CopyButton";
import { spacedJoinCode } from "./joinCodeText";

export function JoinCode({ code }: { code: string }) {
  return (
    <div className="toolbar">
      <span className="code mono" aria-label="Join code">{spacedJoinCode(code)}</span>
      <CopyButton label="Copy code" text={code} />
    </div>
  );
}
