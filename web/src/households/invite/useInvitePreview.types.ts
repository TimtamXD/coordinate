import type { InvitePreview } from "../../api/account.types";

export interface InvitePreviewState {
  preview: InvitePreview | null;
  isBroken: boolean;
}
