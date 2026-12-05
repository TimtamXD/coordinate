import { useEffect, useState } from "react";

export const STILL_LOADING_AFTER_MILLISECONDS = 6000;

export function useStillLoading(): boolean {
  const [isTakingAWhile, setIsTakingAWhile] = useState(false);
  useEffect(() => {
    const noticing = window.setTimeout(() => setIsTakingAWhile(true), STILL_LOADING_AFTER_MILLISECONDS);
    return () => window.clearTimeout(noticing);
  }, []);
  return isTakingAWhile;
}
