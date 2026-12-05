import { StatusNote } from "../../ui/Note";
import { pendingInvite } from "./pendingInvite";

export function InvitedNote() {
  if (!pendingInvite()) return null;
  return <StatusNote>You've been invited to join a household. Make an account or sign in, then tap Join.</StatusNote>;
}
