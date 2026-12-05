import { spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { chromium } from "../../web/node_modules/playwright/index.mjs";

const PORT = 47_900;
const ADDRESS = `http://localhost:${PORT}`;
const ROOT = path.resolve(import.meta.dirname, "../..");
const OUTPUT = path.join(ROOT, "docs/screenshots");
const DAY_MILLISECONDS = 86_400_000;

function dayFromMonday(days) {
  const today = new Date();
  const daysSinceMonday = (today.getUTCDay() + 6) % 7;
  return dayFromToday(days - daysSinceMonday);
}

function dayFromToday(days) {
  return new Date(Date.now() + days * DAY_MILLISECONDS).toISOString().slice(0, 10);
}

async function waitUntilAnswering() {
  for (let attempt = 0; attempt < 100; attempt += 1) {
    if (await fetch(`${ADDRESS}/api/status`).then((reply) => reply.ok).catch(() => false)) return;
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error("Coordinate never answered");
}

function caller(key) {
  return async (method, route, body) => {
    const reply = await fetch(`${ADDRESS}${route}`, { method, headers: { authorization: `Bearer ${key}`, "content-type": "application/json" }, body: body && JSON.stringify(body) });
    return reply.headers.get("content-length") === "0" || reply.status === 204 ? null : reply.json();
  };
}

async function fillTheHome() {
  const setup = await fetch(`${ADDRESS}/api/setup`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ home_name: "Our place", your_name: "Alex" }) }).then((reply) => reply.json());
  const asAlex = caller(setup.key);
  const sam = await asAlex("POST", "/api/members", { name: "Sam" });
  const alexId = setup.member.id;
  const samId = sam.member.id;
  const chores = [
    ["Bins out", samId, "weekly", 0, "19:00", 10],
    ["Groceries", alexId, "weekly", 1, "17:30", 60],
    ["Water the plants", samId, "weekly", 2, "08:00", 10],
    ["Clean the bathroom", alexId, "weekly", 3, "18:00", 45],
    ["Cook for the week", samId, "weekly", 4, "17:00", 90],
    ["Vacuum the lounge", alexId, "weekly", 5, "10:00", 30],
    ["Change the sheets", samId, "weekly", 5, "11:00", 20],
    ["Mop the kitchen", alexId, "weekly", 6, "09:30", 25],
  ];
  for (const [title, assigneeId, cadence, dayOffset, time, minutes] of chores) {
    await asAlex("POST", "/api/chores", { title, assignee_id: assigneeId, cadence, minutes, starts_at: `${dayFromMonday(dayOffset)}T${time}:00` });
  }
  await asAlex("POST", "/api/chores", { title: "Descale the kettle", cadence: "once" });
  const items = [
    ["Milk", "fridge", 1, "L", 1], ["Greek yoghurt", "fridge", 1, "tub", 3], ["Eggs", "fridge", 10, "", 14], ["Spinach", "fridge", 1, "bag", 2],
    ["Dumplings", "freezer", 2, "bags", 60], ["Rice", "pantry", 2, "kg", null], ["Dish tablets", "house", 4, "", null],
  ];
  for (const [name, place, quantity, unit, useInDays] of items) {
    await asAlex("POST", "/api/items", { name, place, quantity, unit, use_by: useInDays === null ? null : dayFromToday(useInDays), low_at: name === "Dish tablets" ? 5 : null });
  }
  const mcp = (body) => fetch(`${ADDRESS}/mcp`, { method: "POST", headers: { authorization: `Bearer ${sam.key}`, "content-type": "application/json" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, ...body }) });
  await mcp({ method: "initialize", params: { clientInfo: { name: "Claude" } } });
  await mcp({ method: "tools/call", params: { name: "post_conversation_note", arguments: { transcript: "Let's swap: I'll do bins this week if you take the bathroom, and we need oat milk.", summary: "Swapped bins and bathroom. Oat milk on the list." } } });
  await mcp({ method: "tools/call", params: { name: "add_to_shopping_list", arguments: { name: "Oat milk" } } });
  return setup.key;
}

async function capture(browser, key, name, place, viewport) {
  const page = await browser.newPage({ viewport, deviceScaleFactor: 2 });
  await page.goto(ADDRESS);
  await page.evaluate((savedKey) => localStorage.setItem("coordinate.key", savedKey), key);
  await page.goto(`${ADDRESS}${place}`);
  await page.waitForLoadState("networkidle");
  await page.screenshot({ path: path.join(OUTPUT, `${name}.png`) });
  await page.close();
}

const dataFolder = fs.mkdtempSync(path.join(os.tmpdir(), "coordinate-readme-"));
const server = spawn(path.join(ROOT, "server/target/release/coordinate"), ["--port", String(PORT), "--data", dataFolder, "--no-open"], { stdio: "ignore" });
try {
  await waitUntilAnswering();
  const key = await fillTheHome();
  fs.mkdirSync(OUTPUT, { recursive: true });
  const browser = await chromium.launch({ executablePath: "/opt/pw-browsers/chromium" });
  const desktop = { width: 1280, height: 860 };
  await capture(browser, key, "home", "/", desktop);
  await capture(browser, key, "chores", "/chores", desktop);
  await capture(browser, key, "fridge", "/fridge", desktop);
  await capture(browser, key, "agents", "/people", desktop);
  await browser.close();
} finally {
  server.kill();
  fs.rmSync(dataFolder, { recursive: true, force: true });
}
