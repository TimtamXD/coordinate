import { useCallback, useEffect, useState } from "react";
import { households } from "../../api/account";
import type { InviteLink } from "../../api/account.types";

export function useInviteLink() {
  const [link, setLink] = useState<InviteLink | null>(null);
  const load = useCallback(() => {
    households.inviteLink().then(setLink, () => setLink(null));
  }, []);
  useEffect(load, [load]);
  const stop = async () => {
    setLink(null);
    await households.stopInviteLink();
    load();
  };
  return { link, stop };
}
