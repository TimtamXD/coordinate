import type { BannerSupport, BrowserAbilities } from "./bannerSupport.types";

export function bannerSupport(browser: BrowserAbilities): BannerSupport {
  if (browser.isAppleMobile && !browser.isOpenedFromHomeScreen) return "needs-home-screen";
  if (!browser.hasServiceWorker || !browser.hasPushManager || !browser.hasNotifications) return "unsupported";
  if (browser.permission === "denied") return "blocked";
  return "ready";
}

export function thisBrowser(): BrowserAbilities {
  const standalone = (navigator as Navigator & { standalone?: boolean }).standalone === true;
  const isTouchMac = navigator.userAgent.includes("Macintosh") && navigator.maxTouchPoints > 1;
  return {
    hasServiceWorker: "serviceWorker" in navigator,
    hasPushManager: "PushManager" in window,
    hasNotifications: "Notification" in window,
    permission: "Notification" in window ? Notification.permission : "default",
    isAppleMobile: /iPhone|iPad|iPod/.test(navigator.userAgent) || isTouchMac,
    isOpenedFromHomeScreen: standalone || window.matchMedia?.("(display-mode: standalone)").matches === true,
  };
}
