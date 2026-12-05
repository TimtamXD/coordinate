import { expect, setUpHome, test } from "./household-fixture";

const WASHINGTON_SERVER_TOKYO_DATABASE = { runs_in: "Washington DC", database_in: "Tokyo", move_to: "Tokyo", move_to_code: "hnd1" };

test("an owner whose server is far from its database is shown how to move it", async ({ page }) => {
  await page.route("**/api/hosting/region", (route) => route.fulfill({ json: WASHINGTON_SERVER_TOKYO_DATABASE }));

  await setUpHome(page);

  const advice = page.getByRole("region", { name: "Make Coordinate faster" });
  await expect(advice).toContainText("Coordinate runs in Washington DC, but your database is in Tokyo.");
  await expect(advice).toContainText("Tokyo (hnd1)");
  await expect(advice.getByRole("link", { name: "Open Vercel" })).toHaveAttribute("href", "https://vercel.com/dashboard");
});

test("when the server already sits by its database, Today shows no advice", async ({ page }) => {
  await setUpHome(page);

  await expect(page.getByRole("region", { name: "What changed" })).toBeVisible();
  await expect(page.getByRole("region", { name: "Make Coordinate faster" })).toHaveCount(0);
});
