import type { ReactNode } from "react";
import type { Member } from "../api/household.types";
import { FEEDBACK_PLACE, MAIN_PLACES } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { Chip } from "../ui/Chip";

interface SidebarProps {
  currentPath: string;
  members: Member[];
  children: ReactNode;
}

export function Sidebar({ currentPath, members, children }: SidebarProps) {
  return (
    <nav aria-label="Main" className="sidebar">
      {children}
      {MAIN_PLACES.map((place) => (
        <PlaceLink key={place.path} path={place.path} isCurrent={place.path === currentPath} className="sidebar-link">
          {place.label}
        </PlaceLink>
      ))}
      <div className="label sidebar-link">People</div>
      {members.map((member) => (
        <div key={member.id} className="sidebar-link">
          <Chip text={member.name.slice(0, 1)} tone={member.colour} /> {member.name}
        </div>
      ))}
      <PlaceLink path={FEEDBACK_PLACE.path} isCurrent={FEEDBACK_PLACE.path === currentPath} className="sidebar-link sidebar-feedback">
        {FEEDBACK_PLACE.label}
      </PlaceLink>
    </nav>
  );
}
