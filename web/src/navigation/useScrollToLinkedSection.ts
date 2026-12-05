import { useEffect } from "react";
import { NAVIGATED } from "./useCurrentPath";

function scrollToLinkedSection(): void {
  const sectionId = window.location.hash.slice(1);
  if (sectionId) document.getElementById(sectionId)?.scrollIntoView({ block: "start" });
}

export function useScrollToLinkedSection(isReady: boolean): void {
  useEffect(() => {
    if (!isReady) return;
    scrollToLinkedSection();
    window.addEventListener(NAVIGATED, scrollToLinkedSection);
    return () => window.removeEventListener(NAVIGATED, scrollToLinkedSection);
  }, [isReady]);
}
