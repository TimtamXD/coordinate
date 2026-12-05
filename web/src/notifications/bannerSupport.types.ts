export type BannerSupport = "ready" | "needs-home-screen" | "blocked" | "unsupported";

export interface BrowserAbilities {
  hasServiceWorker: boolean;
  hasPushManager: boolean;
  hasNotifications: boolean;
  permission: NotificationPermission;
  isAppleMobile: boolean;
  isOpenedFromHomeScreen: boolean;
}

export type DeviceBannerState = BannerSupport | "checking" | "off" | "asking" | "on" | "failed";

export interface DeviceBanners {
  state: DeviceBannerState;
  turnOn: () => Promise<void>;
  turnOff: () => Promise<void>;
}
