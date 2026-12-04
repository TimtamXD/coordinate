import { test as base, expect, type Page } from "@playwright/test";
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

export async function setUpHome(page: Page, homeName = "Our place", yourName = "Alex"): Promise<void> {
  await page.goto("/");
  await page.getByLabel("Name your home").fill(homeName);
  await page.getByLabel("Your name").fill(yourName);
  await page.getByRole("button", { name: "Start" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toContainText(yourName);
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
