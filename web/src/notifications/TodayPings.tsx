import { pingsApi } from "../api/notifications";
import { useResource } from "../api/useResource";
import { PingsForYou } from "./PingsForYou";
import { TurnOnInvite } from "./TurnOnInvite";
import { useDeviceBanners } from "./useDeviceBanners";

export function TodayPings() {
  const pings = useResource(pingsApi.list);
  const banners = useDeviceBanners();
  const pingsForYou = pings.value?.for_you ?? [];
  if (pings.isLoading) return null;
  return pingsForYou.length > 0 ? <PingsForYou pings={pingsForYou} onChange={pings.reload} /> : <TurnOnInvite banners={banners} />;
}
