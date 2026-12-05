import type { Reach } from "../api/notifications.types";
import { clockTime } from "../time/formatting";

export const LONGEST_PING_CHARACTERS = 140;

export const QUICK_PINGS = ["Can you call me?", "Take the bins out", "Running late", "Need a hand"];

export function reachedText(reached: Reach, name: string): string {
  if (reached === "banner") return `Sent. ${name} gets a banner now.`;
  if (reached === "quiet") return `Sent. It’s quiet overnight for ${name}, so they’ll see it in the morning.`;
  return `Sent. ${name} will see it next time they open Coordinate.`;
}

export function characterCount(message: string): string {
  return `${message.length} / ${LONGEST_PING_CHARACTERS}`;
}

export function instantFromLocalTime(value: string): string {
  return new Date(value).toISOString();
}

export function localMoment(date: Date): string {
  const offsetMilliseconds = date.getTimezoneOffset() * 60_000;
  return new Date(date.getTime() - offsetMilliseconds).toISOString();
}

export function reminderTime(dueAt: string, now: Date): string {
  const due = new Date(dueAt);
  const time = clockTime(localMoment(due));
  if (due.toDateString() === now.toDateString()) return `Today · ${time}`;
  const day = due.toLocaleDateString("en-AU", { weekday: "short", day: "numeric", month: "short" }).replace(",", "");
  return `${day} · ${time}`;
}
