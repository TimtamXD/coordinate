import type { ReactNode } from "react";
import { MAIN_PLACES } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";

interface SidebarProps {
  currentPath: string;
  children: ReactNode;
  footer: ReactNode;
}

export function Sidebar({ currentPath, children, footer }: SidebarProps) {
  return (
    <nav aria-label="Main" className="sidebar only-wide">
      {children}
      {MAIN_PLACES.map((place) => (
        <PlaceLink key={place.path} path={place.path} isCurrent={place.path === currentPath} className="sidebar-link">
          <place.icon />
          {place.label}
        </PlaceLink>
      ))}
      <div className="sidebar-foot">{footer}</div>
    </nav>
  );
}
