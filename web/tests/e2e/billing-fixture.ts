import type { Page } from "@playwright/test";
import type { BillingOn } from "../../src/api/billing.types";

export function trialPlan(overrides: Partial<BillingOn> = {}): BillingOn {
  return {
    billing: "on",
    state: "trial",
    plan: null,
    had_trial: true,
    ever_paid: false,
    trial_ends_at: "2027-01-04T08:00:00",
    trial_days_left: 5,
    paid_until: null,
    can_change_things: true,
    can_manage: true,
    owners: ["Alex"],
    prices: [
      { plan: "yearly", cents: 4900, every: "year" },
      { plan: "monthly", cents: 499, every: "month" },
    ],
    ...overrides,
  };
}

export const PAID_YEARLY: Partial<BillingOn> = { state: "paid", plan: "yearly", paid_until: "2027-01-04T08:00:00", trial_days_left: null, ever_paid: true };
export const ENDED: Partial<BillingOn> = { state: "ended", trial_days_left: null, can_change_things: false };

export class HostedBilling {
  private plan: BillingOn;
  readonly checkouts: string[] = [];

  constructor(private readonly page: Page, plan: BillingOn) {
    this.plan = plan;
  }

  static async on(page: Page, plan: BillingOn = trialPlan()): Promise<HostedBilling> {
    const billing = new HostedBilling(page, plan);
    await page.route("**/api/billing", (route) => route.fulfill({ json: billing.plan }));
    return billing;
  }

  becomes(changes: Partial<BillingOn>): void {
    this.plan = { ...this.plan, ...changes };
  }

  async stripeSendsBackTo(path: string): Promise<void> {
    await this.page.route("**/api/billing/checkout", async (route) => {
      this.checkouts.push(route.request().postDataJSON().plan);
      await route.fulfill({ json: { url: path } });
    });
  }

  async stripeIsDown(): Promise<void> {
    await this.page.route("**/api/billing/checkout", (route) => route.fulfill({ status: 503, json: { error: "Couldn't reach Stripe just now. Nothing was charged. Try again in a moment." } }));
  }

  async portalIs(path: string): Promise<void> {
    await this.page.route("**/api/billing/manage", (route) => route.fulfill({ json: { url: path } }));
  }

  async changesWaitForAPlan(message: string): Promise<void> {
    await this.page.route("**/api/chores", (route) =>
      route.request().method() === "POST" ? route.fulfill({ status: 402, json: { error: message, code: "choose_a_plan" } }) : route.fallback(),
    );
  }
}
