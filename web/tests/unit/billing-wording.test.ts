import type { BillingOn } from "../../src/api/billing.types";
import { firstPaymentLine, money, noticeOnToday, planDetail, shortDate, yearlySavingLine } from "../../src/billing/billingWording";

const PRICES: BillingOn["prices"] = [
  { plan: "yearly", cents: 4900, every: "year" },
  { plan: "monthly", cents: 499, every: "month" },
];

function plan(overrides: Partial<BillingOn> = {}): BillingOn {
  return {
    billing: "on",
    state: "trial",
    plan: null,
    had_trial: true,
    ever_paid: false,
    trial_ends_at: "2027-01-04T08:00:00",
    trial_days_left: 23,
    paid_until: null,
    can_change_things: true,
    can_manage: true,
    owners: ["Alex"],
    prices: PRICES,
    ...overrides,
  };
}

describe("money on the plan page", () => {
  it("shows whole dollars without cents", () => {
    expect(money(4900)).toBe("A$49");
  });

  it("shows dollars and cents when there are cents", () => {
    expect(money(499)).toBe("A$4.99");
  });

  it("says what yearly costs a month and how much it saves", () => {
    expect(yearlySavingLine(PRICES)).toBe("About A$4.08 a month. Saves A$10.88 compared with paying monthly");
  });
});

describe("dates on the plan page", () => {
  it("reads the end of the trial as a short day in Sydney", () => {
    expect(shortDate("2027-01-04T08:00:00", "Australia/Sydney")).toBe("Mon 4 Jan 2027");
  });
});

describe("what the plan says", () => {
  it("counts down the trial", () => {
    expect(planDetail(plan(), "Australia/Sydney")).toBe("23 days left · ends Mon 4 Jan 2027");
  });

  it("says a single day in the singular", () => {
    expect(planDetail(plan({ trial_days_left: 1 }), "Australia/Sydney")).toBe("1 day left · ends Mon 4 Jan 2027");
  });

  it("shows a paid plan's price and when it renews", () => {
    expect(planDetail(plan({ state: "paid", plan: "yearly", paid_until: "2027-01-04T08:00:00" }), "Australia/Sydney")).toBe("A$49 a year · next payment Mon 4 Jan 2027");
  });

  it("says when a cancelled plan stops", () => {
    expect(planDetail(plan({ state: "cancelling", plan: "monthly", paid_until: "2027-02-04T08:00:00" }), "Australia/Sydney")).toBe("Cancelled · everything works until Thu 4 Feb 2027");
  });

  it("states the first payment amount and date during the trial", () => {
    expect(firstPaymentLine(plan(), "yearly", "Australia/Sydney")).toBe("Your first payment of A$49 is on Mon 4 Jan 2027, when your trial ends. Choosing now doesn’t cut the trial short. Cancel before then and you pay nothing.");
  });

  it("says the first payment is today once the trial is nearly over", () => {
    expect(firstPaymentLine(plan({ trial_days_left: 1 }), "monthly", "Australia/Sydney")).toBe("You pay A$4.99 today, then each month until you cancel.");
  });

  it("says the first payment is today after the trial", () => {
    expect(firstPaymentLine(plan({ state: "ended", trial_days_left: null }), "yearly", "Australia/Sydney")).toBe("You pay A$49 today, then each year until you cancel.");
  });
});

describe("the line on Today", () => {
  it("stays quiet for the first three weeks of the trial", () => {
    expect(noticeOnToday(plan({ trial_days_left: 8 }), "Australia/Sydney")).toBeNull();
  });

  it("reminds an owner in the last week", () => {
    expect(noticeOnToday(plan({ trial_days_left: 7 }), "Australia/Sydney")?.text).toBe("Your free trial ends Mon 4 Jan. Choose a plan to keep adding and changing things after that.");
  });

  it("doesn't remind a member during the trial", () => {
    expect(noticeOnToday(plan({ trial_days_left: 3, can_manage: false }), "Australia/Sydney")).toBeNull();
  });

  it("tells a member who can choose a plan once it ends", () => {
    expect(noticeOnToday(plan({ state: "ended", can_manage: false, can_change_things: false, trial_days_left: null }), "Australia/Sydney")?.text).toBe("Your free trial has ended. Everything is kept. Ask Alex to choose a plan to keep changing things.");
  });

  it("says a plan has ended rather than a trial once someone has paid", () => {
    expect(noticeOnToday(plan({ state: "ended", ever_paid: true, can_change_things: false, trial_days_left: null }), "Australia/Sydney")?.text).toBe("Your plan has ended. Everything is kept: you can look and download a backup.");
  });

  it("tells an owner whose card was declined", () => {
    expect(noticeOnToday(plan({ state: "payment_failed", plan: "monthly", trial_days_left: null }), "Australia/Sydney")?.text).toBe("Your card didn’t go through. Update it to keep changing things.");
  });
});
