import { notificationsApi } from "../api/notifications";
import type { DeviceSubscription } from "../api/notifications.types";

const SERVICE_WORKER = "/sw.js";

function keyBytes(base64Url: string): Uint8Array<ArrayBuffer> {
  const base64 = base64Url.replaceAll("-", "+").replaceAll("_", "/");
  const text = atob(base64.padEnd(Math.ceil(base64.length / 4) * 4, "="));
  return Uint8Array.from(text, (character) => character.charCodeAt(0));
}

export function registerServiceWorker(): void {
  if ("serviceWorker" in navigator) navigator.serviceWorker.register(SERVICE_WORKER).catch(() => undefined);
}

async function pushManager(): Promise<PushManager> {
  const registration = await navigator.serviceWorker.register(SERVICE_WORKER);
  return registration.pushManager;
}

export async function currentSubscription(): Promise<PushSubscription | null> {
  if (!("serviceWorker" in navigator) || !("PushManager" in window)) return null;
  return (await pushManager()).getSubscription();
}

function deviceFrom(subscription: PushSubscription): DeviceSubscription {
  const json = subscription.toJSON();
  return {
    endpoint: subscription.endpoint,
    keys: { p256dh: json.keys?.p256dh ?? "", auth: json.keys?.auth ?? "" },
    time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  };
}

export async function turnOnBanners(): Promise<boolean> {
  const permission = await Notification.requestPermission();
  if (permission !== "granted") return false;
  const { public_key: publicKey } = await notificationsApi.pushKey();
  const subscription = await (await pushManager()).subscribe({ userVisibleOnly: true, applicationServerKey: keyBytes(publicKey) });
  await notificationsApi.turnOn(deviceFrom(subscription));
  return true;
}

export async function turnOffBanners(): Promise<void> {
  const subscription = await currentSubscription();
  if (!subscription) return;
  await notificationsApi.turnOff(subscription.endpoint);
  await subscription.unsubscribe();
}
