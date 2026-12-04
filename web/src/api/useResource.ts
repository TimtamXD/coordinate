import { useCallback, useEffect, useRef, useState } from "react";
import type { Resource } from "./useResource.types";

export function useResource<Value>(load: () => Promise<Value>, reloadWhen = ""): Resource<Value> {
  const [value, setValue] = useState<Value | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [version, setVersion] = useState(0);
  const latestLoad = useRef(load);
  useEffect(() => {
    latestLoad.current = load;
  });
  useEffect(() => {
    let isCurrent = true;
    latestLoad
      .current()
      .then((loaded) => isCurrent && setValue(loaded))
      .catch(() => undefined)
      .finally(() => isCurrent && setIsLoading(false));
    return () => {
      isCurrent = false;
    };
  }, [reloadWhen, version]);
  const reload = useCallback(() => setVersion((current) => current + 1), []);
  return { value, isLoading, reload };
}
