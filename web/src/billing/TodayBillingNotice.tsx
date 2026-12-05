import { useState } from "react";
import { BILLING_PLACE } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { Button } from "../ui/Button";
import { noticeOnToday } from "./billingWording";
import { billingIsOn, useBilling } from "./useBilling";

const PUT_AWAY = "coordinate.billing-notice-put-away";

export function TodayBillingNotice() {
  const billing = useBilling();
  const [putAwayUntil, setPutAwayUntil] = useState(() => sessionStorage.getItem(PUT_AWAY));
  if (!billingIsOn(billing.value)) return null;
  const notice = noticeOnToday(billing.value);
  if (!notice || (notice.canDismiss && putAwayUntil === billing.value.trial_ends_at)) return null;
  const putAway = () => {
    sessionStorage.setItem(PUT_AWAY, billing.value?.billing === "on" ? billing.value.trial_ends_at : "");
    setPutAwayUntil(sessionStorage.getItem(PUT_AWAY));
  };
  return (
    <div role="status" className={`billing-notice billing-notice-${notice.tone}`}>
      <span>{notice.text}</span>
      {notice.action && <PlaceLink path={BILLING_PLACE.path}>{notice.action}</PlaceLink>}
      {notice.canDismiss && <Button isPill onClick={putAway}>Not now</Button>}
    </div>
  );
}
