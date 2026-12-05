import { expect, openAccountMenu, setUpHome, test } from "./household-fixture";
import { ENDED, HostedBilling, PAID_YEARLY, trialPlan } from "./billing-fixture";
import { addChore } from "./chore-steps";
import { walkFlow } from "./flows/walkFlow";

async function openPlanAndBilling(page: import("@playwright/test").Page): Promise<void> {
  await openAccountMenu(page);
  await page.getByRole("link", { name: /Plan & billing/ }).click();
}

test("an owner picks yearly, pays on Stripe and sees the plan", async ({ page }) => {
  const billing = await HostedBilling.on(page);
  await billing.stripeSendsBackTo("/billing?checkout=done");
  await setUpHome(page);

  await walkFlow(page, "choose-a-plan", [
    async () => {
      await expect(page.getByRole("status").filter({ hasText: "Your free trial ends" })).toBeVisible();
    },
    async () => {
      await openPlanAndBilling(page);
      await expect(page.getByRole("region", { name: "Your plan" })).toContainText("5 days left");
    },
    async () => {
      await expect(page.getByRole("radio", { name: /Yearly/ })).toBeChecked();
      await expect(page.getByText("Your first payment of A$49 is on")).toBeVisible();
      await page.getByRole("button", { name: "Continue to payment" }).click();
    },
    async () => {
      await expect(page.getByText("Confirming your payment…")).toBeVisible();
      billing.becomes(PAID_YEARLY);
    },
    async () => {
      await expect(page.getByText("Thanks! You’re on Yearly.")).toBeVisible();
      await expect(page.getByRole("region", { name: "Your plan" })).toContainText("A$49 a year");
    },
  ]);
  expect(billing.checkouts).toEqual(["yearly"]);
});

test("choosing monthly says the monthly first payment", async ({ page }) => {
  await HostedBilling.on(page);
  await setUpHome(page);
  await openPlanAndBilling(page);

  await page.getByRole("radio", { name: /Monthly/ }).check();

  await expect(page.getByText("Your first payment of A$4.99 is on")).toBeVisible();
});

test("problems on the way to Stripe charge nothing", async ({ page }) => {
  const billing = await HostedBilling.on(page);
  await setUpHome(page);
  await openPlanAndBilling(page);

  await walkFlow(page, "billing-problems", [
    async () => {
      await billing.stripeIsDown();
      await page.getByRole("button", { name: "Continue to payment" }).click();
      await expect(page.getByRole("alert")).toContainText("Nothing was charged");
    },
    async () => {
      await page.goto("/billing?checkout=left");
      await expect(page.getByRole("status").filter({ hasText: "No payment was taken" })).toBeVisible();
      await expect(page.getByRole("radio", { name: /Yearly/ })).toBeChecked();
    },
  ]);
});

test("a paying owner opens Manage billing on Stripe", async ({ page }) => {
  const billing = await HostedBilling.on(page, trialPlan(PAID_YEARLY));
  await billing.portalIs("/billing?portal=back");
  await setUpHome(page);

  await walkFlow(page, "manage-billing", [
    async () => {
      await openPlanAndBilling(page);
      await expect(page.getByRole("region", { name: "Your plan" })).toContainText("next payment Mon 4 Jan 2027");
    },
    async () => {
      await page.getByRole("button", { name: "Manage billing" }).click();
      await expect(page).toHaveURL(/portal=back/);
    },
  ]);
});

test("after the trial the household is look-only and says so", async ({ page }) => {
  const billing = await HostedBilling.on(page, trialPlan(ENDED));
  await billing.changesWaitForAPlan("Your free trial has ended. Everything is kept and you can still look. Choose a plan in Plan & billing to keep changing things.");
  await setUpHome(page);

  await walkFlow(page, "after-the-trial", [
    async () => {
      await expect(page.getByRole("status").filter({ hasText: "Your free trial has ended" })).toBeVisible();
      await expect(page.getByRole("link", { name: "Choose a plan to keep changing things" })).toBeVisible();
    },
    async () => {
      await addChore(page, "Water the plants");
      await expect(page.getByRole("alert")).toContainText("Choose a plan in Plan & billing");
    },
    async () => {
      billing.becomes({ can_manage: false });
      await page.getByRole("link", { name: "Today" }).click();
      await page.reload();
      await expect(page.getByRole("status").filter({ hasText: "Ask Alex to choose a plan" })).toBeVisible();
    },
  ]);
});

test("a member sees the plan but not the buttons", async ({ page }) => {
  await HostedBilling.on(page, trialPlan({ can_manage: false }));
  await setUpHome(page);
  await openPlanAndBilling(page);

  await expect(page.getByText("Alex is the owner, so only Alex can choose or change the plan.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Continue to payment" })).toHaveCount(0);
});

test("the last-week reminder on Today can be put away", async ({ page }) => {
  await HostedBilling.on(page);
  await setUpHome(page);

  await page.getByRole("status").filter({ hasText: "Your free trial ends" }).getByRole("button", { name: "Not now" }).click();

  await expect(page.getByText("Your free trial ends")).toHaveCount(0);
});

test("a free copy shows nothing about plans or paying", async ({ page }) => {
  await setUpHome(page);

  await openAccountMenu(page);

  await expect(page.getByRole("link", { name: /Plan & billing/ })).toHaveCount(0);
  await expect(page.getByText("free trial")).toHaveCount(0);
});
