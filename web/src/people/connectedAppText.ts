const DAY_AND_MONTH: Intl.DateTimeFormatOptions = { day: "numeric", month: "short" };

export function shortDate(storedTime: string): string {
  return new Date(storedTime.replace(" ", "T")).toLocaleDateString("en-AU", DAY_AND_MONTH);
}
