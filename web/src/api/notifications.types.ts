export type Reach = "banner" | "quiet" | "in_app";

export interface Ping {
  id: string;
  from_member_id: string;
  from_name: string;
  to_member_id: string;
  to_name: string;
  message: string;
  sent_at: string;
  read_at: string | null;
}

export interface PingsView {
  for_you: Ping[];
  sent: Ping[];
}

export interface PingSent {
  ping: Ping;
  reached: Reach;
}

export interface Reminder {
  id: string;
  for_member_id: string;
  for_name: string;
  set_by_member_id: string;
  set_by_name: string;
  message: string;
  due_at: string;
}

export interface ReminderDraft {
  for: string;
  message: string;
  at: string;
}

export interface NotificationSettings {
  pings: boolean;
  reminders: boolean;
  quiet_overnight: boolean;
  minutes_before_chores: number;
  time_zone: string;
}

export interface BannerReach {
  member_id: string;
  gets_banners: boolean;
}

export interface DeviceSubscription {
  endpoint: string;
  keys: { p256dh: string; auth: string };
  time_zone: string;
}

export type InboxKind = "ping" | "reminder" | "chore";

export interface InboxItem {
  kind: InboxKind;
  id: string;
  title: string;
  from_member_id: string | null;
  from_name: string | null;
  starts_at: string | null;
  at: string;
  is_new: boolean;
}

export interface Inbox {
  new_count: number;
  items: InboxItem[];
}
