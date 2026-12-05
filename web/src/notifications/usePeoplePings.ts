import { useState } from "react";
import type { Member } from "../api/household.types";
import { notificationsApi } from "../api/notifications";
import { useResource } from "../api/useResource";
import type { PingTarget } from "./pingSheet.types";

export function usePeoplePings(myId: string | undefined) {
  const [target, setTarget] = useState<PingTarget | null>(null);
  const reach = useResource(notificationsApi.people);
  const getsBanners = (person: Member) => reach.value?.find((entry) => entry.member_id === person.id)?.gets_banners;
  return {
    target,
    open: (person: Member) => setTarget({ person, isYou: person.id === myId }),
    close: () => setTarget(null),
    getsBanners,
  };
}
