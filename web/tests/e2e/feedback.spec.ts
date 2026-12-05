import { expect, setUpHome, test } from "./household-fixture";
import type { Page } from "@playwright/test";

async function openFeedback(page: Page): Promise<void> {
  await setUpHome(page);
  await page.getByRole("link", { name: "Send feedback" }).click();
}

test("someone who has sent nothing sees an empty list and a ready form", async ({ page }) => {
  await openFeedback(page);

  await expect(page.getByRole("region", { name: "What you’ve sent" })).toContainText("Nothing sent yet");
  await expect(page.getByRole("radio", { name: "Idea" })).toBeChecked();
});

test("sent feedback is saved, thanked and listed with its kind", async ({ page }) => {
  await openFeedback(page);

  await page.getByRole("radio", { name: "Something’s broken" }).check();
  await page.getByLabel("Your feedback").fill("The fridge tile still said 3 after I used the last egg.");
  await page.getByRole("button", { name: "Send feedback" }).click();

  await expect(page.getByRole("status")).toContainText("Thanks, your feedback is saved.");
  await expect(page.getByLabel("Your feedback")).toHaveValue("");
  const sent = page.getByRole("region", { name: "What you’ve sent" });
  await expect(sent).toContainText("Something’s broken");
  await expect(sent).toContainText("The fridge tile still said 3 after I used the last egg.");
});

test("sending blank feedback asks for a few words and keeps focus in the box", async ({ page }) => {
  await openFeedback(page);

  await page.getByRole("button", { name: "Send feedback" }).click();

  await expect(page.getByRole("alert")).toContainText("Write a few words first.");
  await expect(page.getByLabel("Your feedback")).toBeFocused();
  await expect(page.getByLabel("Your feedback")).toHaveAttribute("aria-invalid", "true");
});

test("feedback that looks like code is shown as plain words", async ({ page }) => {
  await openFeedback(page);

  await page.getByLabel("Your feedback").fill("<b>bold?</b> <script>alert(1)</script>");
  await page.getByRole("button", { name: "Send feedback" }).click();

  await expect(page.getByRole("region", { name: "What you’ve sent" })).toContainText("<b>bold?</b> <script>alert(1)</script>");
});

test("the box stops at 2,000 characters and counts down near the end", async ({ page }) => {
  await openFeedback(page);

  await page.getByLabel("Your feedback").fill("a".repeat(2050));

  await expect(page.getByLabel("Your feedback")).toHaveValue("a".repeat(2000));
  await expect(page.getByText("No characters left")).toBeVisible();
});

test("you can delete feedback you sent", async ({ page }) => {
  await openFeedback(page);
  await page.getByLabel("Your feedback").fill("Changed my mind");
  await page.getByRole("button", { name: "Send feedback" }).click();

  await page.getByRole("button", { name: "Delete this feedback" }).click();

  await expect(page.getByRole("region", { name: "What you’ve sent" })).toContainText("Nothing sent yet");
});

test("if Coordinate has stopped, your words stay in the box", async ({ page, household }) => {
  await openFeedback(page);
  await page.getByLabel("Your feedback").fill("Please keep these words");
  household.stop();

  await page.getByRole("button", { name: "Send feedback" }).click();

  await expect(page.getByRole("alert").filter({ hasText: "your words are still here" })).toBeVisible();
  await expect(page.getByLabel("Your feedback")).toHaveValue("Please keep these words");
});
