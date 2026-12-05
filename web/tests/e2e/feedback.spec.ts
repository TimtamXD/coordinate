import type { Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

async function openFeedback(page: Page): Promise<void> {
  await setUpHome(page);
  await page.getByRole("link", { name: "Send feedback" }).click();
}

const sentList = (page: Page) => page.getByRole("region", { name: "What you’ve sent" });

test("feedback is written, saved, listed with its kind, and can be deleted", async ({ page }) => {
  await setUpHome(page);

  await walkFlow(page, "send-feedback", [
    async () => {
      await page.getByRole("link", { name: "Send feedback" }).click();
      await expect(sentList(page)).toContainText("Nothing sent yet");
      await expect(page.getByRole("radio", { name: "Idea" })).toBeChecked();
    },
    async () => {
      await page.getByRole("radio", { name: "Something’s broken" }).check();
      await page.getByLabel("Your feedback").fill("The fridge tile still said 3 after I used the last egg.");
    },
    async () => {
      await page.getByRole("button", { name: "Send feedback" }).click();
      await expect(page.getByRole("status")).toContainText("Thanks, your feedback is saved.");
      await expect(page.getByLabel("Your feedback")).toHaveValue("");
      await expect(sentList(page)).toContainText("Something’s broken");
      await expect(sentList(page)).toContainText("The fridge tile still said 3 after I used the last egg.");
    },
    async () => {
      await page.getByRole("button", { name: "Delete this feedback" }).click();
      await expect(sentList(page)).toContainText("Nothing sent yet");
    },
  ]);
});

test("blank feedback asks for words, and feedback sent while Coordinate is stopped keeps your words", async ({ page, household }) => {
  await openFeedback(page);

  await walkFlow(page, "feedback-problems", [
    async () => {
      await page.getByRole("button", { name: "Send feedback" }).click();
    },
    async () => {
      await expect(page.getByRole("alert")).toContainText("Write a few words first.");
      await expect(page.getByLabel("Your feedback")).toBeFocused();
      await expect(page.getByLabel("Your feedback")).toHaveAttribute("aria-invalid", "true");
    },
    async () => {
      await page.getByLabel("Your feedback").fill("Please keep these words");
      household.stop();
      await page.getByRole("button", { name: "Send feedback" }).click();
    },
    async () => {
      await expect(page.getByRole("alert").filter({ hasText: "your words are still here" })).toBeVisible();
      await expect(page.getByLabel("Your feedback")).toHaveValue("Please keep these words");
    },
  ]);
});

test("feedback that looks like code is shown as plain words", async ({ page }) => {
  await openFeedback(page);

  await page.getByLabel("Your feedback").fill("<b>bold?</b> <script>alert(1)</script>");
  await page.getByRole("button", { name: "Send feedback" }).click();

  await expect(sentList(page)).toContainText("<b>bold?</b> <script>alert(1)</script>");
});

test("the box stops at 2,000 characters and counts down near the end", async ({ page }) => {
  await openFeedback(page);

  await page.getByLabel("Your feedback").fill("a".repeat(2050));

  await expect(page.getByLabel("Your feedback")).toHaveValue("a".repeat(2000));
  await expect(page.getByText("No characters left")).toBeVisible();
});
