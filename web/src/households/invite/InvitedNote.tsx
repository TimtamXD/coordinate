import type { InvitePreview } from "../../api/account.types";
import { StatusNote } from "../../ui/Note";
import { pendingInvite } from "./pendingInvite";
import { invitedLine } from "./useInvitePreview";

export function InvitedNote({ preview }: { preview: InvitePreview | null }) {
  if (preview) return <StatusNote>{invitedLine(preview)} Make an account and you're in, no code needed.</StatusNote>;
  if (!pendingInvite()) return null;
  return <StatusNote>You've been invited to join a household. Make an account or sign in, then tap Join.</StatusNote>;
}
