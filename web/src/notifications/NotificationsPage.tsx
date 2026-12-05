import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { PageHeader } from "../ui/PageHeader";
import { ComingUp } from "./ComingUp";
import { ThisDevicePanel } from "./ThisDevicePanel";
import { useDeviceBanners } from "./useDeviceBanners";
import { WhatReachesYou } from "./WhatReachesYou";

export function NotificationsPage() {
  const banners = useDeviceBanners();
  const me = useResource(household.me);
  return (
    <>
      <PageHeader kicker="Your account" title="Notifications" />
      <div className="panels">
        <ThisDevicePanel banners={banners} />
        <WhatReachesYou />
        {me.value && <ComingUp myId={me.value.id} />}
      </div>
    </>
  );
}
