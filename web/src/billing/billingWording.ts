import type { BillingOn, PlanName, PlanPrice } from "../api/billing.types";
import type { TodayNotice } from "./billing.types";

const CENTS_IN_A_DOLLAR = 100;
const MONTHS_IN_A_YEAR = 12;
const LAST_WEEK_OF_TRIAL = 7;

function asUtc(moment: string): Date {
  return new Date(`${moment}Z`);
}

export function money(cents: number): string {
  const dollars = cents / CENTS_IN_A_DOLLAR;
  return `A$${Number.isInteger(dollars) ? dollars : dollars.toFixed(2)}`;
}

export function shortDate(moment: string, timeZone?: string): string {
  const parts = new Intl.DateTimeFormat("en-AU", { weekday: "short", day: "numeric", month: "short", year: "numeric", timeZone }).formatToParts(asUtc(moment));
  const part = (type: string) => parts.find((piece) => piece.type === type)?.value ?? "";
  return `${part("weekday")} ${part("day")} ${part("month")} ${part("year")}`;
}

function dayAndMonth(moment: string, timeZone?: string): string {
  return shortDate(moment, timeZone).split(" ").slice(0, 3).join(" ");
}

export function priceFor(prices: PlanPrice[], plan: PlanName): PlanPrice {
  return prices.find((price) => price.plan === plan) ?? prices[0];
}

export function yearlySavingLine(prices: PlanPrice[]): string {
  const yearly = priceFor(prices, "yearly").cents;
  const monthly = priceFor(prices, "monthly").cents;
  const perMonth = Math.floor(yearly / MONTHS_IN_A_YEAR);
  const saving = monthly * MONTHS_IN_A_YEAR - yearly;
  return `About ${money(perMonth)} a month. Saves ${money(saving)} compared with paying monthly`;
}

function daysLeft(days: number): string {
  return `${days} ${days === 1 ? "day" : "days"} left`;
}

function priceLine(view: BillingOn): string {
  const price = priceFor(view.prices, view.plan ?? "monthly");
  return `${money(price.cents)} a ${price.every}`;
}

export function planTitle(view: BillingOn): string {
  if (view.state === "trial") return "Free trial";
  if (view.state === "ended") return "No plan";
  const name = view.plan === "yearly" ? "Yearly" : "Monthly";
  return view.state === "cancelling" ? `${name} · cancelled` : name;
}

export function planDetail(view: BillingOn, timeZone?: string): string {
  const paidUntil = view.paid_until ? shortDate(view.paid_until, timeZone) : "";
  switch (view.state) {
    case "trial":
      return `${daysLeft(view.trial_days_left ?? 0)} · ends ${shortDate(view.trial_ends_at, timeZone)}`;
    case "paid":
      return `${priceLine(view)} · next payment ${paidUntil}`;
    case "payment_failed":
      return `${priceLine(view)} · your last payment didn’t go through`;
    case "cancelling":
      return `Cancelled · everything works until ${paidUntil}`;
    case "ended":
      return view.ever_paid ? "Your plan has ended" : view.had_trial ? "Your free trial has ended" : "Your free trial was used on another household";
  }
}

export function firstPaymentLine(view: BillingOn, plan: PlanName, timeZone?: string): string {
  const price = priceFor(view.prices, plan);
  const isTrialLongEnough = view.state === "trial" && (view.trial_days_left ?? 0) > 2;
  if (!isTrialLongEnough) return `You pay ${money(price.cents)} today, then each ${price.every} until you cancel.`;
  return `Your first payment of ${money(price.cents)} is on ${shortDate(view.trial_ends_at, timeZone)}, when your trial ends. Choosing now doesn’t cut the trial short. Cancel before then and you pay nothing.`;
}

function ownerNames(owners: string[]): string {
  return owners.length === 0 ? "an owner" : owners.join(" or ");
}

export function noticeOnToday(view: BillingOn, timeZone?: string): TodayNotice | null {
  if (view.state === "ended") {
    const what = view.ever_paid ? "Your plan has ended" : "Your free trial has ended";
    if (!view.can_manage) return { tone: "salmon", text: `${what}. Everything is kept. Ask ${ownerNames(view.owners)} to choose a plan to keep changing things.`, canDismiss: false };
    return { tone: "salmon", text: `${what}. Everything is kept: you can look and download a backup.`, action: "Choose a plan to keep changing things", canDismiss: false };
  }
  if (!view.can_manage) return null;
  if (view.state === "payment_failed") return { tone: "salmon", text: "Your card didn’t go through. Update it to keep changing things.", action: "Plan & billing", canDismiss: false };
  if (view.state === "trial" && (view.trial_days_left ?? 0) <= LAST_WEEK_OF_TRIAL) {
    return { tone: "butter", text: `Your free trial ends ${dayAndMonth(view.trial_ends_at, timeZone)}. Choose a plan to keep adding and changing things after that.`, action: "Choose a plan", canDismiss: true };
  }
  return null;
}
