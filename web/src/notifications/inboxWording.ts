import type { InboxItem } from "../api/notifications.types";
import { clockTime } from "../time/formatting";
import type { InboxDay } from "./inboxDay.types";
import { localMoment } from "./pingWording";

const LARGEST_BADGE_COUNT = 9;
const MILLISECONDS_IN_DAY = 86_400_000;

export function bellLabel(count: number): string {
  return count > 0 ? `Inbox, ${count} new` : "Inbox";
}

export function bellBadge(count: number): string {
  if (count === 0) return "";
  return count > LARGEST_BADGE_COUNT ? `${LARGEST_BADGE_COUNT}+` : String(count);
}

const timeOf = (item: InboxItem): string => clockTime(localMoment(new Date(item.at)));

export function inboxTitle(item: InboxItem): string {
  return item.kind === "chore" && item.starts_at ? `${item.title} at ${clockTime(item.starts_at)}` : item.title;
}

function whoFrom(item: InboxItem, myId: string): string {
  if (item.kind === "chore") return "Your chore";
  if (item.kind === "ping") return item.from_name ?? "Someone";
  return item.from_member_id === myId ? "Set by you" : `Set by ${item.from_name ?? "someone"}`;
}

export function inboxLine(item: InboxItem, myId: string): string {
  return `${whoFrom(item, myId)} · ${timeOf(item)}`;
}

function dayTitle(moment: Date, now: Date): string {
  if (moment.toDateString() === now.toDateString()) return "Today";
  if (moment.toDateString() === new Date(now.getTime() - MILLISECONDS_IN_DAY).toDateString()) return "Yesterday";
  const weekday = moment.toLocaleDateString("en-AU", { weekday: "long" });
  const month = moment.toLocaleDateString("en-AU", { month: "long" });
  return `${weekday} ${moment.getDate()} ${month}`;
}

export function inboxDays(items: InboxItem[], now: Date): InboxDay[] {
  const days: InboxDay[] = [];
  for (const item of items) {
    const title = dayTitle(new Date(item.at), now);
    const latest = days[days.length - 1];
    if (latest?.title === title) latest.items.push(item);
    else days.push({ title, items: [item] });
  }
  return days;
}
