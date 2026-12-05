import { useCallback, useEffect, useState } from "react";
import { bannerSupport, thisBrowser } from "./bannerSupport";
import type { DeviceBanners, DeviceBannerState } from "./bannerSupport.types";
import { currentSubscription, turnOffBanners, turnOnBanners } from "./browserBanners";

export function useDeviceBanners(): DeviceBanners {
  const [state, setState] = useState<DeviceBannerState>(() => {
    const support = bannerSupport(thisBrowser());
    return support === "ready" ? "checking" : support;
  });
  useEffect(() => {
    if (bannerSupport(thisBrowser()) !== "ready") return;
    currentSubscription()
      .then((subscription) => setState(subscription ? "on" : "off"))
      .catch(() => setState("off"));
  }, []);
  const turnOn = useCallback(async () => {
    setState("asking");
    try {
      const isOn = await turnOnBanners();
      setState(isOn ? "on" : bannerSupport(thisBrowser()) === "blocked" ? "blocked" : "off");
    } catch {
      setState("failed");
    }
  }, []);
  const turnOff = useCallback(async () => {
    await turnOffBanners();
    setState("off");
  }, []);
  return { state, turnOn, turnOff };
}
