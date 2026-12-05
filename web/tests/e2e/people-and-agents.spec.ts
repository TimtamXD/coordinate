import type { Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";

test("inviting Sam shows Sam's key once so it can be handed over", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "People & agents" }).click();

  await page.getByLabel("Their name").fill("Sam");
  await page.getByRole("button", { name: "Invite" }).click();

  await expect(page.getByRole("region", { name: "Sam's key" })).toBeVisible();
  await expect(page.getByRole("region", { name: "People in this home" })).toContainText("Sam");
});

test("the connect panel gives a ready-to-paste Claude Code command", async ({ page }) => {
  await setUpHome(page);
  await page.getByRole("link", { name: "People & agents" }).click();

  await expect(page.getByRole("region", { name: "Connect your AI agent" })).toContainText("claude mcp add --transport http coordinate");
});

test("an agent's voice note and change appear on the home page, and the change can be undone", async ({ page, household }) => {
  await setUpHome(page);
  const key = await page.evaluate(() => localStorage.getItem("coordinate.key"));
  const mcp = (body: object) =>
    fetch(`${household.address}/mcp`, { method: "POST", headers: { authorization: `Bearer ${key}`, "content-type": "application/json" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, ...body }) });
  await mcp({ method: "initialize", params: { clientInfo: { name: "Claude" } } });
  await mcp({ method: "tools/call", params: { name: "post_conversation_note", arguments: { transcript: "We need oat milk", summary: "Shopping" } } });
  await mcp({ method: "tools/call", params: { name: "add_to_shopping_list", arguments: { name: "Oat milk" } } });

  await page.reload();
  const inbox = page.getByRole("region", { name: "From your agents" });
  await expect(inbox).toContainText("We need oat milk");
  await page.getByRole("region", { name: "What changed" }).getByRole("button", { name: "Undo Shopping list: Oat milk" }).click();

  await expect(page.getByRole("region", { name: "What changed" })).toContainText("Undone");
});

test("when Coordinate stops, the page says so instead of failing quietly", async ({ page, household }) => {
  await setUpHome(page);

  household.stop();
  await page.getByRole("link", { name: "Chores" }).click();

  await expect(page.getByRole("alert")).toContainText("Coordinate has stopped");
});

const GROK_REGION = { name: "Grok" };
const TUNNEL_ADDRESS = "https://quiet-river-1234.trycloudflare.com";

async function openPeopleWithTunnel(page: Page, tunnel: object) {
  await page.route("**/api/status", async (route) => {
    const reply = await route.fetch();
    await route.fulfill({ response: reply, json: { ...(await reply.json()), tunnel } });
  });
  await setUpHome(page);
  await page.getByRole("link", { name: "People & agents" }).click();
}

test("without a tunnel, Grok's part of the agent panel explains the one command that gives Grok an address", async ({ page }) => {
  await openPeopleWithTunnel(page, { state: "off" });

  await expect(page.getByRole("region", { name: "Connect your AI agent" }).getByRole("region", GROK_REGION)).toContainText("coordinate --tunnel");
});

test("while the tunnel opens, Grok's part says the address is on its way", async ({ page }) => {
  await openPeopleWithTunnel(page, { state: "opening" });

  await expect(page.getByRole("region", GROK_REGION).getByRole("status")).toContainText("Opening a public address");
});

test("when the tunnel is ready, the Grok address is hidden until Show is pressed", async ({ page }) => {
  await openPeopleWithTunnel(page, { state: "ready", address: TUNNEL_ADDRESS });
  const grok = page.getByRole("region", GROK_REGION);
  await expect(grok).toContainText("https://••••.trycloudflare.com/mcp/••••");

  await grok.getByRole("button", { name: "Show" }).click();

  await expect(grok).toContainText(`${TUNNEL_ADDRESS}/mcp/`);
});

test("copying the Grok address says Copied", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await openPeopleWithTunnel(page, { state: "ready", address: TUNNEL_ADDRESS });

  await page.getByRole("button", { name: "Copy Grok address" }).click();

  await expect(page.getByRole("region", GROK_REGION).getByRole("button", { name: "Copied" })).toBeVisible();
});

test("when the tunnel stops, Grok's part warns that Grok can't reach Coordinate", async ({ page }) => {
  await openPeopleWithTunnel(page, { state: "stopped" });

  await expect(page.getByRole("region", GROK_REGION).getByRole("alert")).toContainText("Grok can’t reach Coordinate");
});
