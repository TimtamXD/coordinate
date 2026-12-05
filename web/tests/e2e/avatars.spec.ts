import type { Page } from "@playwright/test";
import { connectAgent, expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

async function openPeopleAndAgents(page: Page) {
  await page.getByRole("link", { name: /^People/ }).filter({ visible: true }).first().click();
}

async function pickAvatar(page: Page, openButton: string, dialogTitle: string, avatarName: string) {
  await page.getByRole("button", { name: openButton }).click();
  const picker = page.getByRole("dialog", { name: dialogTitle });
  await picker.getByRole("radio", { name: avatarName }).check();
  await picker.getByRole("button", { name: "Save" }).click();
}

test("people and agents each get a fun avatar they can change", async ({ page, household }) => {
  await setUpHome(page);
  const agents = page.getByRole("region", { name: "Agents" });
  const people = page.getByRole("region", { name: "People in Our place" });

  await walkFlow(page, "choose-an-avatar", [
    async () => {
      await openPeopleAndAgents(page);
      await expect(agents).toContainText("Agents show here");
    },
    async () => {
      const useTool = await connectAgent(page, household.address, "Grok");
      await useTool("add_to_shopping_list", { name: "Oat milk" });
      await page.getByRole("link", { name: "Today" }).filter({ visible: true }).first().click();
      const changes = page.getByRole("region", { name: "What changed" });
      await expect(changes).toContainText("Grok for Alex");
      await expect(changes.locator("[data-avatar='agent']")).toBeVisible();
    },
    async () => {
      await openPeopleAndAgents(page);
      await expect(people.getByRole("img", { name: /^Alex's avatar/ })).toBeVisible();
      await expect(agents.getByRole("img", { name: /^Grok's avatar/ })).toBeVisible();
    },
    async () => {
      await pickAvatar(page, "Change your avatar", "Pick your avatar", "Pebble");
      await expect(people.getByRole("img", { name: "Alex's avatar, pebble" })).toBeVisible();
    },
    async () => {
      await pickAvatar(page, "Change Grok's avatar", "Pick Grok's avatar", "Pixel");
      await expect(agents.getByRole("img", { name: "Grok's avatar, pixel" })).toBeVisible();
    },
    async () => {
      household.stop();
      await pickAvatar(page, "Change your avatar", "Pick your avatar", "Sunny");
      await expect(page.getByRole("dialog", { name: "Pick your avatar" }).getByRole("alert")).toContainText("Can't reach Coordinate");
      await expect(people.getByRole("img", { name: "Alex's avatar, pebble" })).toBeVisible();
    },
  ]);
});

test("on a phone, changes show who made them and the avatar picker fits", async ({ page, household }) => {
  await setUpHome(page);
  await page.setViewportSize({ width: 360, height: 760 });
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_to_shopping_list", { name: "Eggs" });
  await page.reload();

  await expect(page.getByRole("region", { name: "What changed" }).locator("[data-avatar='agent']")).toBeVisible();
  await openPeopleAndAgents(page);
  await page.getByRole("button", { name: "Change your avatar" }).click();
  await expect(page.getByRole("dialog", { name: "Pick your avatar" }).getByRole("button", { name: "Save" })).toBeInViewport();
});
