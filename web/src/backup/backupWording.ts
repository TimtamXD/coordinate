import type { BackupStatus, ListCounts } from "../api/backup.types";
import { clockTime, daysBetween } from "../time/formatting";
import type { LastBackupLine } from "./backupWording.types";

export const LARGEST_BACKUP_BYTES = 25 * 1024 * 1024;
const DAYS_BEFORE_A_NUDGE = 30;

export function shortDate(moment: string): string {
  const date = new Date(`${moment.slice(0, 10)}T00:00:00Z`);
  const month = date.toLocaleDateString("en-AU", { month: "short", timeZone: "UTC" });
  return `${date.getUTCDate()} ${month}`;
}

export function lastBackupLine(status: BackupStatus, today: string): LastBackupLine {
  if (!status.last_backup_at) return { title: "No backup yet", detail: "Download one and keep it somewhere safe", isOverdue: false };
  const age = daysBetween(status.last_backup_at, today);
  if (age > DAYS_BEFORE_A_NUDGE) return { title: `Last backup ${shortDate(status.last_backup_at)}, ${age} days ago`, detail: "Worth downloading a fresh one", isOverdue: true };
  const downloadedBy = status.downloaded_by ?? "someone who has left";
  return { title: `Last backup ${shortDate(status.last_backup_at)}, ${clockTime(status.last_backup_at)}`, detail: `Downloaded by ${downloadedBy}`, isOverdue: false };
}

export function thingsCount(count: number): string {
  return count === 1 ? "1 thing" : `${count} things`;
}

export function totalOf(counts: ListCounts): number {
  return counts.chores + counts.fridge_and_house + counts.shopping;
}

export function addsLine(counts: ListCounts): string {
  const parts = [
    counts.chores > 0 ? `${counts.chores} ${counts.chores === 1 ? "chore" : "chores"}` : "",
    counts.fridge_and_house > 0 ? `${counts.fridge_and_house} fridge & house` : "",
    counts.shopping > 0 ? `${counts.shopping} shopping` : "",
  ];
  return parts.filter(Boolean).join(" · ");
}

export function isTooBigToRestore(bytes: number): boolean {
  return bytes > LARGEST_BACKUP_BYTES;
}
