import { useEffect, useState } from "react";

export const NAVIGATED = "coordinate:navigated";
const IN_APP_STEP = { isInApp: true };

export function cameFromInsideTheApp(): boolean {
  return window.history.state?.isInApp === true;
}

export function goTo(path: string): void {
  window.history.pushState(IN_APP_STEP, "", path);
  window.dispatchEvent(new Event(NAVIGATED));
}

export function useCurrentPath(): string {
  const [path, setPath] = useState(window.location.pathname);
  useEffect(() => {
    const update = () => setPath(window.location.pathname);
    window.addEventListener(NAVIGATED, update);
    window.addEventListener("popstate", update);
    return () => {
      window.removeEventListener(NAVIGATED, update);
      window.removeEventListener("popstate", update);
    };
  }, []);
  return path;
}
