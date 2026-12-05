import type { Page } from "@playwright/test";
import { expect, openAccountMenu, setUpHome, test } from "./household-fixture";
import { addChore, todayAt } from "./chore-steps";

const PHONE = { width: 390, height: 844 };

async function tickOff(page: Page, title: string): Promise<void> {
  await page.getByRole("link", { name: "Today" }).click();
  await page.getByRole("button", { name: `Tick off ${title}` }).click();
}

function partyBanner(page: Page) {
  return page.getByText("All done today!");
}

test("ticking off the last chore of the day throws an all done party", async ({ page }) => {
  // Arrange
  await setUpHome(page);
  await addChore(page, "Water the plants", todayAt("23:00"));

  // Act
  await tickOff(page, "Water the plants");

  // Assert
  await expect(partyBanner(page)).toBeVisible();
  await expect(page.locator("[aria-live=polite]").filter({ hasText: "All done today" })).toHaveCount(1);
  await expect(partyBanner(page)).toBeHidden({ timeout: 5000 });
});

test("a chore that leaves others still to do gets a small confetti pop, not the party", async ({ page }) => {
  // Arrange
  await setUpHome(page);
  await addChore(page, "Water the plants", todayAt("23:00"));
  await addChore(page, "Feed the cat", todayAt("23:30"));

  // Act
  await tickOff(page, "Water the plants");

  // Assert
  await expect(page.locator(".confetti-piece").first()).toBeAttached();
  await expect(partyBanner(page)).toHaveCount(0);
});

test("the all done party plays only once a day, even after undo and ticking again", async ({ page }) => {
  // Arrange
  await setUpHome(page);
  await addChore(page, "Water the plants", todayAt("23:00"));
  await tickOff(page, "Water the plants");
  await page.getByRole("status").getByRole("button", { name: "Undo" }).click();

  // Act
  await page.getByRole("button", { name: "Tick off Water the plants" }).click();

  // Assert
  await expect(page.getByRole("status")).toContainText("Ticked off: Water the plants");
  await expect(partyBanner(page)).toHaveCount(0);
});

test("undo stops the party straight away", async ({ page }) => {
  // Arrange
  await setUpHome(page);
  await addChore(page, "Water the plants", todayAt("23:00"));
  await tickOff(page, "Water the plants");
  await expect(partyBanner(page)).toBeVisible();

  // Act
  await page.getByRole("status").getByRole("button", { name: "Undo" }).click();

  // Assert
  await expect(partyBanner(page)).toHaveCount(0);
});

test("with reduced motion, ticking off shows a still Nice! sticker and no flying confetti", async ({ page }) => {
  // Arrange
  await page.emulateMedia({ reducedMotion: "reduce" });
  await setUpHome(page);
  await addChore(page, "Water the plants", todayAt("23:00"));
  await addChore(page, "Feed the cat", todayAt("23:30"));

  // Act
  await tickOff(page, "Water the plants");

  // Assert
  await expect(page.getByText("Nice!")).toBeVisible();
  await expect(page.locator(".confetti-piece")).toHaveCount(0);
});

test("sounds can be switched off in the account menu, and stay off", async ({ page }) => {
  // Arrange
  await setUpHome(page);
  await openAccountMenu(page);

  // Act
  await page.getByRole("switch", { name: "Sounds" }).click();
  await page.reload();
  await openAccountMenu(page);

  // Assert
  await expect(page.getByRole("switch", { name: "Sounds" })).toHaveAttribute("aria-checked", "false");
});

test("on a phone the tab highlight slides under the tab you pick", async ({ page }) => {
  // Arrange
  await setUpHome(page);
  await page.setViewportSize(PHONE);
  const tabs = page.getByRole("navigation", { name: "Places" });

  // Act
  await tabs.getByRole("link", { name: "Fridge" }).click();
  await page.waitForTimeout(400);

  // Assert
  const highlight = await page.locator(".tab-blob").boundingBox();
  const fridgeTab = await tabs.getByRole("link", { name: "Fridge" }).boundingBox();
  expect(Math.abs((highlight?.x ?? 0) - (fridgeTab?.x ?? 999))).toBeLessThan(3);
});
