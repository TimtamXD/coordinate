import type { MouseEvent, ReactNode } from "react";
import { goTo } from "./useCurrentPath";

interface PlaceLinkProps {
  path: string;
  isCurrent?: boolean;
  className?: string;
  onFollow?: () => void;
  label?: string;
  children: ReactNode;
}

export function PlaceLink({ path, isCurrent = false, className, onFollow, label, children }: PlaceLinkProps) {
  const follow = (event: MouseEvent) => {
    event.preventDefault();
    goTo(path);
    onFollow?.();
  };
  return (
    <a href={path} onClick={follow} className={className} aria-label={label} aria-current={isCurrent ? "page" : undefined}>
      {children}
    </a>
  );
}
