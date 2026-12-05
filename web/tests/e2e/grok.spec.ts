import type { Page } from "@playwright/test";
import { expect, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const TUNNEL_ADDRESS = "https://quiet-river-1234.trycloudflare.com";

const shownTunnels = new WeakMap<Page, object>();

async function showTunnel(page: Page, tunnel: object): Promise<void> {
  if (!shownTunnels.has(page)) {
    await page.route("**/api/status", async (route) => {
      const reply = await route.fetch();
      await route.fulfill({ response: reply, json: { ...(await reply.json()), tunnel: shownTunnels.get(page) } });
    });
  }
  shownTunnels.set(page, tunnel);
  await page.reload();
}

test("Grok's part of the agent panel walks from no address to ready, and warns when the address stops", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await setUpHome(page);
  await page.getByRole("link", { name: "People & agents" }).click();
  const grok = page.getByRole("region", { name: "Connect your AI agent" }).getByRole("region", { name: "Grok" });

  await walkFlow(page, "connect-grok", [
    async () => {
      await showTunnel(page, { state: "off" });
      await expect(grok).toContainText("coordinate --tunnel");
    },
    async () => {
      await showTunnel(page, { state: "opening" });
      await expect(grok.getByRole("status")).toContainText("Opening a public address");
    },
    async () => {
      await showTunnel(page, { state: "ready", address: TUNNEL_ADDRESS });
      await expect(grok).toContainText("https://••••.trycloudflare.com/mcp/••••");
    },
    async () => {
      await grok.getByRole("button", { name: "Show" }).click();
      await expect(grok).toContainText(`${TUNNEL_ADDRESS}/mcp/`);
    },
    async () => {
      await grok.getByRole("button", { name: "Copy Grok address" }).click();
      await expect(grok.getByRole("button", { name: "Copied" })).toBeVisible();
    },
    async () => {
      await showTunnel(page, { state: "stopped" });
      await expect(grok.getByRole("alert")).toContainText("Grok can’t reach Coordinate");
    },
  ]);
});
