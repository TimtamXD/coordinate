import { useState } from "react";

export function useNewArrivals(ids: string[]): (id: string) => boolean {
  const [seenOnOpening, setSeenOnOpening] = useState<Set<string> | null>(null);
  if (seenOnOpening === null && ids.length > 0) setSeenOnOpening(new Set(ids));
  return (id: string) => seenOnOpening !== null && !seenOnOpening.has(id);
}
