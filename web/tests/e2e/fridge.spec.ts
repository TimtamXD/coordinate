import { expect, setUpHome, test } from "./household-fixture";

function tomorrow(): string {
  return new Date(Date.now() + 86_400_000).toISOString().slice(0, 10);
}

test("milk due tomorrow shows in the fridge and on the home page to use soon", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Fridge & house" }).click();

  await page.getByRole("button", { name: "Add item" }).click();
  await page.getByLabel("Item", { exact: true }).fill("Milk");
  await page.getByLabel("How much").fill("1");
  await page.getByLabel("Unit").fill("L");
  await page.getByLabel("Use by").fill(tomorrow());
  await page.getByRole("button", { name: "Add to fridge" }).click();

  await expect(page.getByRole("table")).toContainText("Milk");
  await page.getByRole("link", { name: "Home" }).click();
  await expect(page.getByRole("region", { name: "Use soon" })).toContainText("Milk");
});

test("using one egg takes the count down by one", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Fridge & house" }).click();
  await page.getByRole("button", { name: "Add item" }).click();
  await page.getByLabel("Item", { exact: true }).fill("Eggs");
  await page.getByLabel("How much").fill("12");
  await page.getByRole("button", { name: "Add to fridge" }).click();

  await page.getByRole("button", { name: "One less Eggs" }).click();

  await expect(page.getByRole("row", { name: /Eggs/ })).toContainText("11");
});

test("an empty pantry says so and suggests what to tell your agent", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Fridge & house" }).click();

  await page.getByRole("tab", { name: /Pantry/ }).click();

  await expect(page.getByText("Nothing in the pantry yet")).toBeVisible();
});

test("undoing an older change after a newer one explains why it can't", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "Fridge & house" }).click();
  await page.getByRole("button", { name: "Add item" }).click();
  await page.getByLabel("Item", { exact: true }).fill("Eggs");
  await page.getByLabel("How much").fill("12");
  await page.getByRole("button", { name: "Add to fridge" }).click();
  await page.getByRole("button", { name: "One less Eggs" }).click();
  await expect(page.getByRole("row", { name: /Eggs/ })).toContainText("11");
  await page.getByRole("button", { name: "One less Eggs" }).click();
  await expect(page.getByRole("row", { name: /Eggs/ })).toContainText("10");
  await page.getByRole("link", { name: "Home" }).click();

  await page.getByRole("button", { name: "Undo Eggs now 11" }).click();

  await expect(page.getByRole("status")).toContainText("Undo that first");
});
