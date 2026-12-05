import { expect, setUpHome, test } from "./household-fixture";

test("the dashboard only ever talks to Coordinate itself, never to another website", async ({ page, household }) => {
  const outsideAddresses: string[] = [];
  page.on("request", (request) => {
    if (!request.url().startsWith(household.address)) outsideAddresses.push(request.url());
  });

  await setUpHome(page);
  await page.getByRole("link", { name: "Chores" }).click();
  await page.waitForLoadState("networkidle");

  expect(outsideAddresses).toEqual([]);
});

test("the headings still use the Instrument Serif font", async ({ page }) => {
  await setUpHome(page);

  await expect.poll(() => page.evaluate(() => document.fonts.check("46px 'Instrument Serif'"))).toBe(true);
  await expect.poll(() => page.evaluate(() => [...document.fonts].some((font) => font.family.includes("Instrument Serif") && font.status === "loaded"))).toBe(true);
});
