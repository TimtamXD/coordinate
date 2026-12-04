import { useEffect, useState } from "react";

const NAVIGATED = "coordinate:navigated";

export function goTo(path: string): void {
  window.history.pushState({}, "", path);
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
