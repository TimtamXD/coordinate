export type PlanName = "monthly" | "yearly";

export type PlanStateName = "trial" | "paid" | "payment_failed" | "cancelling" | "ended";

export interface PlanPrice {
  plan: PlanName;
  cents: number;
  every: "month" | "year";
}

export interface BillingOff {
  billing: "off";
}

export interface BillingOn {
  billing: "on";
  state: PlanStateName;
  plan: PlanName | null;
  had_trial: boolean;
  ever_paid: boolean;
  trial_ends_at: string;
  trial_days_left: number | null;
  paid_until: string | null;
  can_change_things: boolean;
  can_manage: boolean;
  owners: string[];
  prices: PlanPrice[];
}

export type Billing = BillingOff | BillingOn;

export interface StripePage {
  url: string;
}
