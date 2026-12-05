import type { BannerReach, DeviceSubscription, Inbox, NotificationSettings, PingSent, PingsView, Reach, Reminder, ReminderDraft } from "./notifications.types";
import { request } from "./client";

const at = (id: string) => encodeURIComponent(id);

export const pingsApi = {
  list: () => request<PingsView>("GET", "/api/pings"),
  send: (to: string, message: string) => request<PingSent>("POST", "/api/pings", { to, message }),
  gotIt: (pingId: string) => request<void>("POST", `/api/pings/${at(pingId)}/read`),
};

export const remindersApi = {
  upcoming: () => request<Reminder[]>("GET", "/api/reminders"),
  set: (draft: ReminderDraft) => request<Reminder>("POST", "/api/reminders", draft),
  cancel: (reminderId: string) => request<void>("DELETE", `/api/reminders/${at(reminderId)}`),
  restore: (reminderId: string) => request<Reminder>("POST", `/api/reminders/${at(reminderId)}/restore`),
};

export const notificationsApi = {
  settings: () => request<NotificationSettings>("GET", "/api/notifications/settings"),
  change: (change: Partial<NotificationSettings>) => request<NotificationSettings>("PUT", "/api/notifications/settings", change),
  pushKey: () => request<{ public_key: string }>("GET", "/api/notifications/push-key"),
  people: () => request<BannerReach[]>("GET", "/api/notifications/people"),
  turnOn: (device: DeviceSubscription) => request<void>("POST", "/api/notifications/devices", device),
  turnOff: (endpoint: string) => request<void>("POST", "/api/notifications/devices/forget", { endpoint }),
  test: () => request<{ reached: Reach }>("POST", "/api/notifications/devices/test"),
};

export const inboxApi = {
  load: () => request<Inbox>("GET", "/api/notifications/inbox"),
  markSeen: (upTo: string) => request<void>("POST", "/api/notifications/inbox/seen", { up_to: upTo }),
};
