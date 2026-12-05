import type { ItemView } from "../api/household.types";
import { daysBetween } from "../time/formatting";

const AMOUNT_DECIMALS = 2;
const FRESHNESS_TONES: Record<string, string> = { expired: "salmon", use_soon: "butter", fine: "mint", no_date: "stone" };

export function freshnessTone(item: ItemView): string {
  return FRESHNESS_TONES[item.freshness];
}

export function dueLabel(item: ItemView, today: string): string {
  if (item.use_by === null) return "no date";
  const daysLeft = daysBetween(today, item.use_by);
  if (daysLeft === 0) return "today";
  if (daysLeft === 1) return "tomorrow";
  if (daysLeft === -1) return "yesterday";
  return daysLeft > 0 ? `in ${daysLeft} days` : `${-daysLeft} days ago`;
}

export function amountLabel(item: ItemView): string {
  const amount = Number(item.quantity.toFixed(AMOUNT_DECIMALS)).toString();
  return item.unit ? `${amount} ${item.unit}` : amount;
}
