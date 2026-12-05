import { useState } from "react";
import { shortDate } from "../../people/connectedAppText";
import { Button } from "../../ui/Button";
import { CopyButton } from "../../ui/CopyButton";
import { Dialog } from "../../ui/Dialog";
import { invitePageLink, isReachableByOthers, linkInviteMessage } from "./inviteMessage";
import { useInviteLink } from "./useInviteLink";

const COPIED_FOR = 2500;

async function sendInvite(message: string): Promise<"shared" | "copied"> {
  if (typeof navigator.share === "function") {
    await navigator.share({ text: message }).catch(() => undefined);
    return "shared";
  }
  await navigator.clipboard.writeText(message);
  return "copied";
}

export function InviteSomeone({ householdName }: { householdName: string }) {
  const { link, stop } = useInviteLink();
  const [isAskingToStop, setIsAskingToStop] = useState(false);
  const [isCopied, setIsCopied] = useState(false);
  const origin = window.location.origin;
  if (!link) return null;
  const message = linkInviteMessage({ householdName, token: link.token, origin });
  const invite = async () => {
    if ((await sendInvite(message)) !== "copied") return;
    setIsCopied(true);
    window.setTimeout(() => setIsCopied(false), COPIED_FOR);
  };
  return (
    <section aria-label="Invite someone" className="invite-someone">
      <h3>Invite someone</h3>
      <p className="muted">Send one link. They tap it, make an account and they're in.</p>
      {!isReachableByOthers(origin) && <p className="note">Coordinate only runs on this computer right now, so others can't open the link. Start it with <span className="mono">coordinate --tunnel</span> or host it online first.</p>}
      <Button isStrong className="button-wide" onClick={invite}>{isCopied ? "Invite copied" : "Invite someone"}</Button>
      <p className="muted">Link works until {shortDate(link.expires_at)}.</p>
      <div className="toolbar">
        <CopyButton label="Copy link" text={invitePageLink(origin, link.token)} />
        <Button onClick={() => setIsAskingToStop(true)}>Stop this link</Button>
      </div>
      {isAskingToStop && (
        <Dialog title="Stop this invite link?">
          <p>Nobody new can join with it. People already in {householdName} stay in. The next invite you send uses a new link.</p>
          <div className="toolbar">
            <Button isStrong onClick={() => { setIsAskingToStop(false); stop(); }}>Stop link</Button>
            <Button onClick={() => setIsAskingToStop(false)}>Cancel</Button>
          </div>
        </Dialog>
      )}
    </section>
  );
}
