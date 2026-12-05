import type { Page } from "@playwright/test";
import { expect, newAgentKey, openAccountMenu, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

function agentsPanel(page: Page) {
  return page.getByRole("region", { name: "AI agents" });
}

async function agentCallingItselfCursorAddsPecans(page: Page, address: string): Promise<void> {
  const key = await newAgentKey(page);
  const mcp = (body: object) =>
    fetch(`${address}/mcp`, { method: "POST", headers: { authorization: `Bearer ${key}`, "content-type": "application/json" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, ...body }) });
  await mcp({ method: "initialize", params: { clientInfo: { name: "cursor" } } });
  await mcp({ method: "tools/call", params: { name: "add_item", arguments: { name: "Pecans", place: "pantry" } } });
}

test("naming an agent: it shows who it works for, takes a new name, and past changes follow", async ({ page, household }) => {
  await setUpHome(page);
  await agentCallingItselfCursorAddsPecans(page, household.address);

  await walkFlow(page, "name-your-agents", [
    async () => {
      await page.getByRole("link", { name: "People & agents" }).click();
      await expect(agentsPanel(page).getByRole("listitem").filter({ hasText: "cursor" })).toContainText("works for Alex");
    },
    async () => {
      await agentsPanel(page).getByRole("button", { name: "Rename cursor" }).click();
      await expect(agentsPanel(page).getByLabel("New name for cursor")).toHaveValue("cursor");
    },
    async () => {
      await agentsPanel(page).getByLabel("New name for cursor").fill("  ");
      await agentsPanel(page).getByRole("button", { name: "Save" }).click();
      await expect(agentsPanel(page)).toContainText("Give the agent a name");
    },
    async () => {
      await agentsPanel(page).getByLabel("New name for cursor").fill("Grok");
      await agentsPanel(page).getByRole("button", { name: "Save" }).click();
      await expect(agentsPanel(page).getByRole("listitem")).toContainText("Grok");
      await page.getByRole("link", { name: "Today" }).first().click();
      await expect(page.getByRole("region", { name: "What changed" })).toContainText("Grok for Alex");
    },
  ]);
});

test("with no agents yet, the panel says where to connect one", async ({ page }) => {
  await setUpHome(page);

  await page.getByRole("link", { name: "People & agents" }).click();

  await expect(agentsPanel(page)).toContainText("No AI agents yet");
});

test("on a wide screen the account menu shows in full, nothing cut off", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await setUpHome(page);

  await openAccountMenu(page);

  const menu = page.getByRole("dialog");
  await expect(menu.getByRole("button", { name: "Sign out" })).toBeInViewport({ ratio: 1 });
  await expect(menu.getByRole("link", { name: /Notifications/ })).toBeInViewport({ ratio: 1 });
  const menuBox = await menu.boundingBox();
  const topmostAtRightEdge = await page.evaluate(({ x, y }) => document.elementFromPoint(x, y)?.closest("[role=dialog]") !== null, { x: (menuBox?.x ?? 0) + (menuBox?.width ?? 0) - 6, y: (menuBox?.y ?? 0) + 20 });
  expect(topmostAtRightEdge).toBe(true);
});
