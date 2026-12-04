const AFTERNOON_STARTS = 12;
const EVENING_STARTS = 18;

function partOfDay(hour: number): string {
  if (hour < AFTERNOON_STARTS) return "Morning";
  return hour < EVENING_STARTS ? "Afternoon" : "Evening";
}

function joinNames(names: string[]): string {
  if (names.length <= 1) return names.join("");
  return `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}

export function greeting(hour: number, names: string[]): string {
  return names.length === 0 ? partOfDay(hour) : `${partOfDay(hour)}, ${joinNames(names)}`;
}
