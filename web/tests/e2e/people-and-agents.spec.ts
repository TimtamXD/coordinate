import { expect, newAgentKey, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

test("the connect panel gives a ready-to-paste Claude Code command", async ({ page }) => {
  await setUpHome(page);

  await walkFlow(page, "connect-claude", [
    async () => {
      await page.getByRole("link", { name: "People & agents" }).click();
    },
    async () => {
      await expect(page.getByRole("region", { name: "Connect your AI agent" })).toContainText("claude mcp add --transport http coordinate");
    },
  ]);
});

test("an agent's voice note and change appear on the home page, and the change can be undone", async ({ page, household }) => {
  await setUpHome(page);
  const key = await newAgentKey(page);
  const mcp = (body: object) =>
    fetch(`${household.address}/mcp`, { method: "POST", headers: { authorization: `Bearer ${key}`, "content-type": "application/json" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, ...body }) });

  await walkFlow(page, "hear-from-an-agent", [
    async () => {
      await mcp({ method: "initialize", params: { clientInfo: { name: "Claude" } } });
      await mcp({ method: "tools/call", params: { name: "post_conversation_note", arguments: { transcript: "We need oat milk", summary: "Shopping" } } });
      await mcp({ method: "tools/call", params: { name: "add_to_shopping_list", arguments: { name: "Oat milk" } } });
    },
    async () => {
      await page.reload();
      await expect(page.getByRole("region", { name: "From your agents" })).toContainText("We need oat milk");
    },
    async () => {
      await page.getByRole("region", { name: "What changed" }).getByRole("button", { name: "Undo Shopping list: Oat milk" }).click();
      await expect(page.getByRole("region", { name: "What changed" })).toContainText("Undone");
    },
  ]);
});

test("when Coordinate stops, the page says so instead of failing quietly", async ({ page, household }) => {
  await setUpHome(page);

  await walkFlow(page, "coordinate-stopped", [
    async () => {
      household.stop();
    },
    async () => {
      await page.getByRole("link", { name: "Chores" }).click();
    },
    async () => {
      await expect(page.getByRole("alert")).toContainText("Can't reach Coordinate");
    },
  ]);
});
