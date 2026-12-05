import type { Page } from "@playwright/test";
import { expect, joinWithCode, openAccountMenu, personInNewBrowser, setUpHome, test } from "./household-fixture";
import { browserThatAllowsBanners, browserThatBlockedBanners, iphoneSafariTab } from "./browser-banners";
import { walkFlow } from "./flows/walkFlow";

async function alexAndSam(page: Page, baseURL: string, browser: import("@playwright/test").Browser): Promise<Page> {
  const joinCode = await setUpHome(page);
  const samsPage = await personInNewBrowser(browser, baseURL, "Sam");
  await joinWithCode(samsPage, joinCode, "Our place");
  return samsPage;
}

async function openPingFor(page: Page, name: string): Promise<void> {
  await page.getByRole("link", { name: /People/ }).first().click();
  await page.getByRole("button", { name: `Ping ${name}` }).click();
}

async function openNotifications(page: Page): Promise<void> {
  await openAccountMenu(page);
  await page.getByRole("link", { name: /Notifications/ }).click();
}

const pingSheet = (page: Page) => page.getByRole("dialog", { name: /Ping Sam/ });

test("a ping reaches the other person’s Today page, and Got it clears it", async ({ page, browser, household }) => {
  const samsPage = await alexAndSam(page, household.address, browser);

  await walkFlow(page, "ping-someone", [
    async () => {
      await openPingFor(page, "Sam");
      await expect(pingSheet(page)).toBeVisible();
    },
    async () => {
      await pingSheet(page).getByLabel("What’s up?").fill("Take the bins out, the truck’s on our street");
      await expect(pingSheet(page)).toContainText("44 / 140");
    },
    async () => {
      await pingSheet(page).getByRole("button", { name: "Send ping" }).click();
      await expect(page.getByRole("status")).toContainText("Sent. Sam will see it next time they open Coordinate.");
    },
    async () => {
      await samsPage.goto("/");
      await expect(samsPage.getByRole("region", { name: "Pings for you" })).toContainText("Take the bins out, the truck’s on our street");
    },
    async () => {
      await samsPage.getByRole("button", { name: "Got it, Alex" }).click();
      await expect(samsPage.getByRole("region", { name: "Pings for you" })).toHaveCount(0);
    },
  ]);
});

test("ping later sets a reminder you can see, cancel and bring back", async ({ page, browser, household }) => {
  await alexAndSam(page, household.address, browser);

  await walkFlow(page, "ping-later", [
    async () => {
      await openPingFor(page, "Sam");
      await pingSheet(page).getByLabel("What’s up?").fill("Take the bins out");
      await pingSheet(page).getByRole("button", { name: "Later" }).click();
    },
    async () => {
      await pingSheet(page).getByLabel("When").fill("2030-06-01T18:00");
      await pingSheet(page).getByRole("button", { name: "Set reminder" }).click();
      await expect(page.getByRole("status")).toContainText("Reminder set for Sam.");
    },
    async () => {
      await openNotifications(page);
      await expect(page.getByRole("region", { name: "Coming up" })).toContainText("Take the bins out");
      await expect(page.getByRole("region", { name: "Coming up" })).toContainText("For Sam");
    },
    async () => {
      await page.getByRole("button", { name: "Cancel Take the bins out" }).click();
      await expect(page.getByRole("region", { name: "Coming up" })).toContainText("Nothing coming up");
      await page.getByRole("status").getByRole("button", { name: "Undo" }).click();
      await expect(page.getByRole("region", { name: "Coming up" })).toContainText("Take the bins out");
    },
  ]);
});

test("a reminder for a time that has passed asks for a later one", async ({ page, browser, household }) => {
  await alexAndSam(page, household.address, browser);
  await openPingFor(page, "Sam");
  await pingSheet(page).getByLabel("What’s up?").fill("Too late");
  await pingSheet(page).getByRole("button", { name: "Later" }).click();

  await pingSheet(page).getByLabel("When").fill("2020-01-01T18:00");
  await pingSheet(page).getByRole("button", { name: "Set reminder" }).click();

  await expect(pingSheet(page).getByRole("alert")).toContainText("That time has passed. Pick a time from now on.");
});

test("a fourth ping to one person in ten minutes waits kindly, and a blank ping asks for words", async ({ page, browser, household }) => {
  await alexAndSam(page, household.address, browser);

  await walkFlow(page, "too-many-pings", [
    async () => {
      await openPingFor(page, "Sam");
      await pingSheet(page).getByRole("button", { name: "Send ping" }).click();
      await expect(pingSheet(page).getByRole("alert")).toContainText("Write a few words first.");
      for (const message of ["Bins", "Bins when you can?", "Bins please"]) {
        await pingSheet(page).getByLabel("What’s up?").fill(message);
        await pingSheet(page).getByRole("button", { name: "Send ping" }).click();
        await expect(page.getByRole("status")).toContainText("Sent.");
        await page.getByRole("button", { name: "Ping Sam" }).click();
      }
    },
    async () => {
      await pingSheet(page).getByLabel("What’s up?").fill("Bins!");
      await pingSheet(page).getByRole("button", { name: "Send ping" }).click();
      await expect(pingSheet(page).getByRole("alert")).toContainText("Sam’s had a few pings in the last 10 minutes.");
      await expect(pingSheet(page).getByLabel("What’s up?")).toHaveValue("Bins!");
    },
  ]);
});

test("banners are turned on from Today, and you choose what reaches you", async ({ page }) => {
  await browserThatAllowsBanners(page, "alex");
  await setUpHome(page);

  await walkFlow(page, "turn-on-notifications", [
    async () => {
      await expect(page.getByRole("region", { name: "Get pings on this device" })).toBeVisible();
    },
    async () => {
      await page.getByRole("button", { name: "Turn on notifications" }).click();
      await expect(page.getByRole("region", { name: "Get pings on this device" })).toHaveCount(0);
    },
    async () => {
      await openNotifications(page);
      await expect(page.getByRole("region", { name: "This device" })).toContainText("On for this device");
    },
    async () => {
      await page.getByRole("switch", { name: "Quiet overnight" }).click();
      await page.reload();
      await expect(page.getByRole("switch", { name: "Quiet overnight" })).toHaveAttribute("aria-checked", "true");
    },
  ]);
});

test("Not now hides the invite to turn on notifications", async ({ page }) => {
  await browserThatAllowsBanners(page, "alex");
  await setUpHome(page);

  await page.getByRole("button", { name: "Not now" }).click();
  await page.reload();

  await expect(page.getByRole("region", { name: "Get pings on this device" })).toHaveCount(0);
});

test("an iPhone in Safari is told to add Coordinate to the Home Screen first", async ({ page }) => {
  await iphoneSafariTab(page);
  await setUpHome(page);

  await openNotifications(page);

  await expect(page.getByRole("region", { name: "This device" })).toContainText("Add Coordinate to your Home Screen first");
});

test("a browser that blocked notifications says where to allow them", async ({ page }) => {
  await browserThatBlockedBanners(page);
  await setUpHome(page);

  await openNotifications(page);

  await expect(page.getByRole("region", { name: "This device" })).toContainText("Settings › Notifications › Coordinate");
});

test("someone living alone is told to invite people before pinging", async ({ page }) => {
  await setUpHome(page);

  await page.getByRole("link", { name: /People/ }).first().click();

  await expect(page.getByRole("region", { name: /People in/ })).toContainText("Nobody else to ping yet.");
});
