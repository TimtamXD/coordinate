import type { MouseEvent, ReactNode } from "react";
import { goTo } from "./useCurrentPath";

interface PlaceLinkProps {
  path: string;
  isCurrent?: boolean;
  className?: string;
  onFollow?: () => void;
  children: ReactNode;
}

export function PlaceLink({ path, isCurrent = false, className, onFollow, children }: PlaceLinkProps) {
  const follow = (event: MouseEvent) => {
    event.preventDefault();
    goTo(path);
    onFollow?.();
  };
  return (
    <a href={path} onClick={follow} className={className} aria-current={isCurrent ? "page" : undefined}>
      {children}
    </a>
  );
}
