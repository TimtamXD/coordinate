import { useCallback, useEffect, useState } from "react";
import { inboxApi } from "../api/notifications";
import type { InboxLoad } from "./useInbox.types";

export function useInbox() {
  const [load, setLoad] = useState<InboxLoad>({ state: "loading" });
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    let isCurrent = true;
    inboxApi
      .load()
      .then((inbox) => {
        if (!isCurrent) return;
        setLoad({ state: "loaded", inbox });
        const newest = inbox.items[0];
        if (inbox.new_count > 0 && newest) void inboxApi.markSeen(newest.at).catch(() => undefined);
      })
      .catch(() => isCurrent && setLoad({ state: "failed" }));
    return () => {
      isCurrent = false;
    };
  }, [attempt]);
  const tryAgain = useCallback(() => {
    setLoad({ state: "loading" });
    setAttempt((current) => current + 1);
  }, []);
  return { load, tryAgain };
}
