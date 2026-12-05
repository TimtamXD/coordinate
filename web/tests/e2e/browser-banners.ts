import type { Page } from "@playwright/test";

const BROWSER_PUBLIC_KEY = "BB4YUy_UdUwC8wQdnHXOszuD_9gax85P6ILMscmLxYlupGwxHE4v9A3ZajZT5uRURdMt_khuztdcepDGoYiBwKM";
const BROWSER_AUTH = "BwcHBwcHBwcHBwcHBwcHBw";
const IPHONE_SAFARI = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1";

export async function browserThatAllowsBanners(page: Page, device: string): Promise<void> {
  await page.addInitScript(({ endpoint, publicKey, auth }) => {
    let subscription: object | null = null;
    const fakeSubscription = {
      endpoint,
      toJSON: () => ({ endpoint, keys: { p256dh: publicKey, auth } }),
      unsubscribe: async () => {
        subscription = null;
        return true;
      },
    };
    Object.defineProperty(Notification, "permission", { get: () => (subscription ? "granted" : "default") });
    Notification.requestPermission = async () => "granted";
    PushManager.prototype.subscribe = async () => {
      subscription = fakeSubscription;
      return fakeSubscription as unknown as PushSubscription;
    };
    PushManager.prototype.getSubscription = async () => subscription as PushSubscription | null;
  }, { endpoint: `https://fcm.googleapis.com/fcm/send/e2e-${device}`, publicKey: BROWSER_PUBLIC_KEY, auth: BROWSER_AUTH });
}

export async function browserThatBlockedBanners(page: Page): Promise<void> {
  await page.addInitScript(() => {
    Object.defineProperty(Notification, "permission", { get: () => "denied" });
  });
}

export async function iphoneSafariTab(page: Page): Promise<void> {
  await page.addInitScript((userAgent) => {
    Object.defineProperty(navigator, "userAgent", { get: () => userAgent });
    Reflect.deleteProperty(window, "PushManager");
  }, IPHONE_SAFARI);
}
