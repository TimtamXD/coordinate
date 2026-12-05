import { MAIN_PLACES } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";

export function TabBar({ currentPath }: { currentPath: string }) {
  return (
    <nav aria-label="Places" className="tab-bar only-phone">
      {MAIN_PLACES.map((place) => (
        <PlaceLink key={place.path} path={place.path} isCurrent={place.path === currentPath} className="tab">
          <place.icon />
          {place.shortLabel}
        </PlaceLink>
      ))}
    </nav>
  );
}
