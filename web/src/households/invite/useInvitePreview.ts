import { useEffect, useState } from "react";
import { households } from "../../api/account";
import type { InvitePreview } from "../../api/account.types";
import { isInviteLink } from "./pendingInvite";
import type { InvitePreviewState } from "./useInvitePreview.types";

export function useInvitePreview(invite: string | null): InvitePreviewState {
  const [state, setState] = useState<InvitePreviewState>({ preview: null, isBroken: false });
  useEffect(() => {
    if (!isInviteLink(invite)) return;
    households.invitePreview(invite).then(
      (preview) => setState({ preview, isBroken: false }),
      () => setState({ preview: null, isBroken: true }),
    );
  }, [invite]);
  return state;
}

export function invitedLine({ invited_by, household_name, people }: InvitePreview): string {
  return `${invited_by} invited you to ${household_name} (${people} ${people === 1 ? "person" : "people"}).`;
}
