const DAYS_IN_WEEK = 7;
const MILLISECONDS_IN_DAY = 86_400_000;
const NOON = 12;

function asUtcDate(day: string): Date {
  return new Date(`${day.slice(0, 10)}T00:00:00Z`);
}

function asDay(date: Date): string {
  return date.toISOString().slice(0, 10);
}

export function addDays(day: string, days: number): string {
  return asDay(new Date(asUtcDate(day).getTime() + days * MILLISECONDS_IN_DAY));
}

export function daysBetween(fromDay: string, toDay: string): number {
  return Math.round((asUtcDate(toDay).getTime() - asUtcDate(fromDay).getTime()) / MILLISECONDS_IN_DAY);
}

export function clockTime(moment: string): string {
  const [hours, minutes] = moment.slice(11, 16).split(":").map(Number);
  const twelveHour = hours % NOON === 0 ? NOON : hours % NOON;
  const half = hours < NOON ? "am" : "pm";
  return `${twelveHour}:${String(minutes).padStart(2, "0")}${half}`;
}

export function dayLabel(day: string): string {
  const date = asUtcDate(day);
  const weekday = date.toLocaleDateString("en-AU", { weekday: "short", timeZone: "UTC" });
  return `${weekday} ${date.getUTCDate()}`;
}

export function longDate(day: string): string {
  const date = asUtcDate(day);
  const weekday = date.toLocaleDateString("en-AU", { weekday: "long", timeZone: "UTC" });
  const month = date.toLocaleDateString("en-AU", { month: "long", timeZone: "UTC" });
  return `${weekday}, ${date.getUTCDate()} ${month}`;
}

export function mondayOf(day: string): string {
  const daysSinceMonday = (asUtcDate(day).getUTCDay() + DAYS_IN_WEEK - 1) % DAYS_IN_WEEK;
  return addDays(day, -daysSinceMonday);
}

export function weekDays(monday: string): string[] {
  return Array.from({ length: DAYS_IN_WEEK }, (_, offset) => addDays(monday, offset));
}

export function shiftWeek(monday: string, weeks: number): string {
  return addDays(monday, weeks * DAYS_IN_WEEK);
}

export function localToday(now: Date = new Date()): string {
  const offsetMilliseconds = now.getTimezoneOffset() * 60_000;
  return new Date(now.getTime() - offsetMilliseconds).toISOString().slice(0, 10);
}
