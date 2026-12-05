import { emailFor, expect, PASSWORD, signUp, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import type { Page } from "@playwright/test";

const RECOVERY_CODE_SHAPE = /^[A-Z0-9]{4}(-[A-Z0-9]{4}){3}$/;

async function signInWith(page: Page, password: string): Promise<void> {
  await page.getByLabel("Email").fill(emailFor("Alex"));
  await page.getByLabel("Password").fill(password);
  await page.getByRole("button", { name: "Sign in" }).click();
}

test("signing up shows the recovery code once, then asks where you live", async ({ page }) => {
  await walkFlow(page, "sign-up", [
    async () => {
      await page.goto("/");
      await page.getByRole("link", { name: "Make an account" }).click();
      await expect(page.getByRole("heading", { name: "Set up Coordinate" })).toBeVisible();
      await page.getByLabel("Your name").fill("Alex");
      await page.getByLabel("Email").fill(emailFor("Alex"));
      await page.getByLabel("Password").fill(PASSWORD);
    },
    async () => {
      await page.getByRole("button", { name: "Create account" }).click();
      await expect(page.getByRole("heading", { name: "Save your recovery code" })).toBeVisible();
      await expect(page.getByLabel("Recovery code")).toHaveText(RECOVERY_CODE_SHAPE);
      await expect(page.getByRole("button", { name: "Continue" })).toBeDisabled();
    },
    async () => {
      await page.getByLabel("I've saved it somewhere safe").check();
      await page.getByRole("button", { name: "Continue" }).click();
      await expect(page.getByRole("heading", { name: "Hi Alex. Where do you live?" })).toBeVisible();
    },
  ]);
});

test("until you tick that you've saved the code, Continue looks greyed out and says why", async ({ page }) => {
  const continueButton = page.getByRole("button", { name: "Continue" });
  const hint = page.getByText("Tick the box once you've saved your code.");
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();
  await page.getByLabel("Your name").fill("Alex");
  await page.getByLabel("Email").fill(emailFor("Alex"));
  await page.getByLabel("Password").fill(PASSWORD);
  await page.getByRole("button", { name: "Create account" }).click();

  await expect(continueButton).toHaveCSS("opacity", "0.4");
  await expect(hint).toBeVisible();

  await page.getByLabel("I've saved it somewhere safe").check();

  await expect(continueButton).toHaveCSS("opacity", "1");
  await expect(hint).toBeHidden();
});

test("signing in, signing out, a wrong password, then a pause after too many tries", async ({ page }) => {
  await signUp(page);
  await page.context().clearCookies();

  await walkFlow(page, "sign-in", [
    async () => {
      await page.goto("/");
      await expect(page.getByRole("heading", { name: "Welcome back" })).toBeVisible();
      await signInWith(page, PASSWORD);
      await expect(page.getByRole("heading", { name: "Hi Alex. Where do you live?" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Sign out" }).click();
      await expect(page.getByRole("heading", { name: "Welcome back" })).toBeVisible();
    },
    async () => {
      await signInWith(page, "not the right password");
      await expect(page.getByRole("alert")).toContainText("That email and password don't match");
    },
    async () => {
      await signInWith(page, "not the right password");
      await signInWith(page, "not the right password");
      await signInWith(page, "not the right password");
      await signInWith(page, "not the right password");
      await signInWith(page, PASSWORD);
      await expect(page.getByRole("alert")).toContainText("Too many tries");
    },
  ]);
});

test("a forgotten password is reset with the recovery code, which is then replaced", async ({ page }) => {
  const recoveryCode = await signUp(page);
  await page.context().clearCookies();

  await walkFlow(page, "reset-password", [
    async () => {
      await page.goto("/");
      await page.getByRole("link", { name: "Forgot password?" }).click();
      await expect(page.getByRole("heading", { name: "Reset your password" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Email").fill(emailFor("Alex"));
      await page.getByLabel("Recovery code").fill("AAAA-BBBB-CCCC-DDDD");
      await page.getByLabel("New password").fill("a much longer new password");
      await page.getByRole("button", { name: "Reset password" }).click();
      await expect(page.getByRole("alert")).toContainText("That email and recovery code don't match");
    },
    async () => {
      await page.getByLabel("Recovery code").fill(recoveryCode);
      await page.getByRole("button", { name: "Reset password" }).click();
      await expect(page.getByRole("heading", { name: "Save your new recovery code" })).toBeVisible();
      await expect(page.getByLabel("Recovery code")).not.toHaveText(recoveryCode);
    },
    async () => {
      await page.getByLabel("I've saved it somewhere safe").check();
      await page.getByRole("button", { name: "Continue" }).click();
      await expect(page.getByRole("heading", { name: "Hi Alex. Where do you live?" })).toBeVisible();
    },
  ]);
});

test("signing up tells you Coordinate is free for households but not for selling, with a link to the terms", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();

  const termsLink = page.getByRole("link", { name: "terms" });

  await expect(page.getByText("Free for you and your household. Not for resale or paid services.")).toBeVisible();
  await expect(termsLink).toHaveAttribute("href", "https://github.com/timmytamz/coordinate/blob/main/TERMS.md");
});
