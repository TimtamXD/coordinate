import { inboxApi } from "../api/notifications";
import { useResource } from "../api/useResource";
import { INBOX_PLACE } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { BellIcon } from "../ui/Icons";
import { bellBadge, bellLabel } from "./inboxWording";

export function InboxBell({ currentPath }: { currentPath: string }) {
  const inbox = useResource(inboxApi.load, currentPath);
  const isHere = currentPath === INBOX_PLACE.path;
  const newCount = isHere ? 0 : (inbox.value?.new_count ?? 0);
  const badge = bellBadge(newCount);
  return (
    <PlaceLink path={INBOX_PLACE.path} isCurrent={isHere} className="inbox-bell" label={bellLabel(newCount)}>
      <BellIcon />
      {badge && <span className="inbox-badge mono" aria-hidden="true">{badge}</span>}
    </PlaceLink>
  );
}
