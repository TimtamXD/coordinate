import { test as base, expect, type Browser, type Page } from "@playwright/test";
import { spawn, type ChildProcess } from "node:child_process";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";

const serverBinary = process.env.COORDINATE_BINARY ?? path.resolve(import.meta.dirname, "../../../server/target/release/coordinate");

interface RunningHousehold {
  address: string;
  stop: () => void;
}

async function freePort(): Promise<number> {
  return new Promise((resolve) => {
    const probe = net.createServer().listen(0, "127.0.0.1", () => {
      const { port } = probe.address() as net.AddressInfo;
      probe.close(() => resolve(port));
    });
  });
}

async function waitUntilAnswering(address: string): Promise<void> {
  for (let attempt = 0; attempt < 100; attempt += 1) {
    const answered = await fetch(`${address}/api/status`).then((response) => response.ok).catch(() => false);
    if (answered) return;
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error(`Coordinate never answered at ${address}`);
}

async function startHousehold(): Promise<RunningHousehold> {
  const port = await freePort();
  const dataFolder = fs.mkdtempSync(path.join(os.tmpdir(), "coordinate-e2e-"));
  const server: ChildProcess = spawn(serverBinary, ["--port", String(port), "--data", dataFolder, "--no-open"], { stdio: "ignore" });
  const address = `http://localhost:${port}`;
  await waitUntilAnswering(address);
  return {
    address,
    stop: () => {
      server.kill();
      fs.rmSync(dataFolder, { recursive: true, force: true });
    },
  };
}

export const PASSWORD = "correct horse battery staple";

export function emailFor(name: string): string {
  return `${name.toLowerCase()}@example.com`;
}

export async function signUp(page: Page, yourName = "Alex"): Promise<string> {
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();
  await page.getByLabel("Your name").fill(yourName);
  await page.getByLabel("Email").fill(emailFor(yourName));
  await page.getByLabel("Password").fill(PASSWORD);
  await page.getByRole("button", { name: "Create account" }).click();
  const recoveryCode = (await page.getByLabel("Recovery code").textContent()) ?? "";
  await page.getByLabel("I've saved it somewhere safe").check();
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByRole("heading", { name: `Hi ${yourName}. Where do you live?` })).toBeVisible();
  return recoveryCode;
}

export async function personInNewBrowser(browser: Browser, baseURL: string, name: string): Promise<Page> {
  const context = await browser.newContext({ baseURL });
  const page = await context.newPage();
  await signUp(page, name);
  return page;
}

export async function startHouseholdNamed(page: Page, householdName: string): Promise<string> {
  await page.getByRole("button", { name: "Start" }).click();
  await page.getByLabel("Household name").fill(householdName);
  await page.getByRole("button", { name: "Start household" }).click();
  const joinCode = (await page.getByLabel("Join code").textContent()) ?? "";
  await page.getByRole("button", { name: `Go to ${householdName}` }).click();
  await expect(page.getByRole("navigation", { name: "Main" })).toContainText(householdName);
  return joinCode;
}

export async function joinWithCode(page: Page, joinCode: string, householdName: string): Promise<void> {
  await page.getByRole("button", { name: "Join" }).click();
  await page.getByLabel("8-digit code").fill(joinCode);
  await page.getByRole("button", { name: "Join", exact: true }).click();
  await page.getByRole("button", { name: `Go to ${householdName}` }).click();
}

export async function setUpHome(page: Page, homeName = "Our place", yourName = "Alex"): Promise<string> {
  await signUp(page, yourName);
  return startHouseholdNamed(page, homeName);
}

export async function openAccountMenu(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Your account and household" }).click();
}

export async function openFeedbackPage(page: Page): Promise<void> {
  await openAccountMenu(page);
  await page.getByRole("link", { name: /Send feedback/ }).click();
}

export async function newAgentKey(page: Page): Promise<string> {
  const householdId = await page.evaluate(() => localStorage.getItem("coordinate.household"));
  const reply = await page.request.post("/api/members/me/key", { headers: { "x-coordinate": "1", "x-coordinate-household": householdId ?? "" } });
  return (await reply.json()).key;
}

export type AgentTool = (tool: string, toolArguments?: object) => Promise<Response>;

export async function connectAgent(page: Page, address: string, agentName: string): Promise<AgentTool> {
  const key = await newAgentKey(page);
  const mcp = (body: object) =>
    fetch(`${address}/mcp`, { method: "POST", headers: { authorization: `Bearer ${key}`, "content-type": "application/json" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, ...body }) });
  await mcp({ method: "initialize", params: { clientInfo: { name: agentName } } });
  return (tool, toolArguments = {}) => mcp({ method: "tools/call", params: { name: tool, arguments: toolArguments } });
}

export const test = base.extend<{ household: RunningHousehold }>({
  household: async ({}, use) => {
    const household = await startHousehold();
    await use(household);
    household.stop();
  },
  baseURL: async ({ household }, use) => {
    await use(household.address);
  },
});

export { expect };
