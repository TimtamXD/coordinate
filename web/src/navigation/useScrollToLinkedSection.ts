import { useEffect } from "react";

export function useScrollToLinkedSection(isReady: boolean): void {
  useEffect(() => {
    const sectionId = window.location.hash.slice(1);
    if (!isReady || !sectionId) return;
    document.getElementById(sectionId)?.scrollIntoView({ block: "start" });
  }, [isReady]);
}
