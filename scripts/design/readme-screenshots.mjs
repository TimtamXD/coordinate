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
const PASSWORD = "correct horse battery staple";
const DESKTOP = { viewport: { width: 1280, height: 860 }, deviceScaleFactor: 2 };
const PHONE = { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true };

function dayFromMonday(days) {
  const daysSinceMonday = (new Date().getUTCDay() + 6) % 7;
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

async function personSignsUp(browser, name) {
  const context = await browser.newContext({ baseURL: ADDRESS });
  const headers = { "x-coordinate": "1" };
  await context.request.post("/api/account/sign-up", { headers, data: { name, email: `${name.toLowerCase()}@example.com`, password: PASSWORD } });
  return { context, headers };
}

function inHousehold(person, householdId) {
  const headers = { ...person.headers, "x-coordinate-household": householdId };
  return async (method, route, data) => (await person.context.request.fetch(route, { method, headers, data })).json().catch(() => null);
}

async function fillTheHome(browser) {
  const alex = await personSignsUp(browser, "Alex");
  const started = await (await alex.context.request.post("/api/households", { headers: alex.headers, data: { name: "Our place" } })).json();
  const householdId = started.household.id;
  const sam = await personSignsUp(browser, "Sam");
  await sam.context.request.post("/api/households/join", { headers: sam.headers, data: { code: started.join_code } });
  const asAlex = inHousehold(alex, householdId);
  const members = await asAlex("GET", "/api/members");
  const idOf = (name) => members.find((member) => member.name === name).id;
  await addChores(asAlex, idOf("Alex"), idOf("Sam"));
  await addFood(asAlex);
  await samsAgentTalks(inHousehold(sam, householdId));
  await sam.context.close();
  return { context: alex.context, householdId };
}

async function addChores(asAlex, alexId, samId) {
  const chores = [
    ["Bins out", samId, 0, "19:00", 10], ["Groceries", alexId, 1, "17:30", 60], ["Water the plants", samId, 2, "08:00", 10],
    ["Clean the bathroom", alexId, 3, "18:00", 45], ["Cook for the week", samId, 4, "17:00", 90], ["Vacuum the lounge", alexId, 5, "10:00", 30],
    ["Change the sheets", samId, 5, "11:00", 20], ["Mop the kitchen", alexId, 6, "09:30", 25],
  ];
  for (const [title, assigneeId, dayOffset, time, minutes] of chores) {
    await asAlex("POST", "/api/chores", { title, assignee_id: assigneeId, cadence: "weekly", minutes, starts_at: `${dayFromMonday(dayOffset)}T${time}:00` });
  }
  await asAlex("POST", "/api/chores", { title: "Descale the kettle", cadence: "once" });
}

async function addFood(asAlex) {
  const items = [
    ["Milk", "fridge", 1, "L", 1], ["Greek yoghurt", "fridge", 1, "tub", 3], ["Eggs", "fridge", 10, "", 14], ["Spinach", "fridge", 1, "bag", 2],
    ["Dumplings", "freezer", 2, "bags", 60], ["Rice", "pantry", 2, "kg", null], ["Dish tablets", "house", 4, "", null],
  ];
  for (const [name, place, quantity, unit, useInDays] of items) {
    await asAlex("POST", "/api/items", { name, place, quantity, unit, use_by: useInDays === null ? null : dayFromToday(useInDays), low_at: name === "Dish tablets" ? 5 : null });
  }
}

async function samsAgentTalks(asSam) {
  const { key } = await asSam("POST", "/api/members/me/key");
  const mcp = (body) => fetch(`${ADDRESS}/mcp`, { method: "POST", headers: { authorization: `Bearer ${key}`, "content-type": "application/json", accept: "application/json, text/event-stream" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, ...body }) });
  await mcp({ method: "initialize", params: { protocolVersion: "2025-06-18", capabilities: {}, clientInfo: { name: "Claude", version: "1" } } });
  await mcp({ method: "tools/call", params: { name: "post_conversation_note", arguments: { transcript: "Let's swap: I'll do bins this week if you take the bathroom, and we need oat milk.", summary: "Swapped bins and bathroom. Oat milk on the list." } } });
  await mcp({ method: "tools/call", params: { name: "add_to_shopping_list", arguments: { name: "Oat milk" } } });
}

async function capture(browser, signedIn, name, place, device) {
  const state = await signedIn.context.storageState();
  const context = await browser.newContext({ ...device, baseURL: ADDRESS, storageState: state });
  const page = await context.newPage();
  await page.addInitScript((householdId) => {
    localStorage.setItem("coordinate.household", householdId);
    localStorage.setItem("coordinate.banner-invite-dismissed", "yes");
  }, signedIn.householdId);
  await page.goto(place);
  await page.waitForLoadState("networkidle");
  await page.screenshot({ path: path.join(OUTPUT, `${name}.png`) });
  await context.close();
}

async function captureSignUp(browser, device, name) {
  const context = await browser.newContext({ ...device, baseURL: ADDRESS });
  const page = await context.newPage();
  await page.goto("/");
  await page.getByRole("link", { name: "Make an account" }).click();
  await page.waitForLoadState("networkidle");
  await page.screenshot({ path: path.join(OUTPUT, `${name}.png`) });
  await context.close();
}

const dataFolder = fs.mkdtempSync(path.join(os.tmpdir(), "coordinate-readme-"));
const server = spawn(path.join(ROOT, "server/target/release/coordinate"), ["--port", String(PORT), "--data", dataFolder, "--no-open"], { stdio: "ignore" });
try {
  await waitUntilAnswering();
  fs.mkdirSync(OUTPUT, { recursive: true });
  const browser = await chromium.launch({ executablePath: "/opt/pw-browsers/chromium" });
  const signedIn = await fillTheHome(browser);
  await captureSignUp(browser, DESKTOP, "sign-up");
  await capture(browser, signedIn, "home", "/", DESKTOP);
  await capture(browser, signedIn, "chores", "/chores", DESKTOP);
  await capture(browser, signedIn, "fridge", "/fridge", DESKTOP);
  await capture(browser, signedIn, "agents", "/people", DESKTOP);
  await capture(browser, signedIn, "phone-today", "/", PHONE);
  await capture(browser, signedIn, "phone-chores", "/chores", PHONE);
  await capture(browser, signedIn, "phone-fridge", "/fridge", PHONE);
  await browser.close();
} finally {
  server.kill();
  fs.rmSync(dataFolder, { recursive: true, force: true });
}
