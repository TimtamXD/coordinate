import fs from "node:fs";
import path from "node:path";
import type { Page } from "@playwright/test";
import { connectAgent, expect, joinWithCode, personInNewBrowser, setUpHome, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";

const BACKUP_FILE_NAME = /^coordinate-our-place-\d{4}-\d{2}-\d{2}\.json$/;

function backupsPanel(page: Page) {
  return page.getByRole("region", { name: "Backups" });
}

async function openBackups(page: Page): Promise<void> {
  await page.getByRole("link", { name: "People & agents" }).click();
  await expect(backupsPanel(page)).toBeVisible();
}

async function downloadBackup(page: Page): Promise<string> {
  const download = page.waitForEvent("download");
  await backupsPanel(page).getByRole("button", { name: "Download backup" }).click();
  const file = await download;
  expect(file.suggestedFilename()).toMatch(BACKUP_FILE_NAME);
  const savedTo = test.info().outputPath(file.suggestedFilename());
  await file.saveAs(savedTo);
  return savedTo;
}

async function chooseRestoreFile(page: Page, file: string): Promise<void> {
  await backupsPanel(page).getByLabel("Restore from a file…").setInputFiles(file);
}

test("an owner downloads the household as a backup and one list as a spreadsheet", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_item", { name: "Milk", place: "fridge" });
  await openBackups(page);

  await walkFlow(page, "back-up-your-household", [
    async () => {
      await expect(backupsPanel(page)).toContainText("No backup yet");
      await expect(backupsPanel(page)).toContainText("Never passwords, keys, emails, pings or reminders");
    },
    async () => {
      await downloadBackup(page);
    },
    async () => {
      await expect(backupsPanel(page)).toContainText("Downloaded by Alex");
    },
    async () => {
      await backupsPanel(page).getByRole("button", { name: "Spreadsheets…" }).click();
      const sheets = page.getByRole("dialog", { name: "Download a spreadsheet" });
      const download = page.waitForEvent("download");
      await sheets.getByRole("button", { name: "Download Fridge & house" }).click();
      expect((await download).suggestedFilename()).toMatch(/^coordinate-fridge-and-house-.*\.csv$/);
    },
  ]);
});

test("an owner restores what went missing, and the same file a second time adds nothing", async ({ page, household }) => {
  await setUpHome(page);
  const useTool = await connectAgent(page, household.address, "Claude");
  await useTool("add_item", { name: "Milk", place: "fridge" });
  await useTool("add_to_shopping_list", { name: "Bread" });
  await openBackups(page);
  const backup = await downloadBackup(page);
  await useTool("remove_item", { name: "Milk" });

  await walkFlow(page, "restore-from-a-backup", [
    async () => {
      await chooseRestoreFile(page, backup);
    },
    async () => {
      const preview = page.getByRole("dialog", { name: "Restore from this backup?" });
      await expect(preview).toContainText("From Our place");
      await expect(preview).toContainText("Adds 1 thing");
      await expect(preview).toContainText("Nothing here is deleted or changed");
    },
    async () => {
      await page.getByRole("button", { name: "Restore 1 thing" }).click();
      await expect(backupsPanel(page)).toContainText("Restored 1 thing");
    },
    async () => {
      await chooseRestoreFile(page, backup);
      await expect(page.getByRole("dialog", { name: "Nothing to add" })).toBeVisible();
    },
  ]);
  await page.getByRole("link", { name: "Fridge & house" }).click();
  await expect(page.getByRole("cell", { name: "Milk", exact: true })).toBeVisible();
});

test("a file that isn't a backup is refused and nothing changes", async ({ page }) => {
  await setUpHome(page);
  await openBackups(page);
  const notABackup = test.info().outputPath("fridge.csv");
  fs.mkdirSync(path.dirname(notABackup), { recursive: true });
  fs.writeFileSync(notABackup, "Name,Place\nMilk,fridge\n");

  await walkFlow(page, "backups-that-cant-be-used", [
    async () => {
      await chooseRestoreFile(page, notABackup);
    },
    async () => {
      await expect(backupsPanel(page).getByRole("alert")).toContainText("That file isn't a Coordinate backup");
      await expect(backupsPanel(page).getByRole("alert")).toContainText("Nothing was changed");
    },
  ]);
});

test("a member sees when the last backup was made but can't download or restore", async ({ page, browser, baseURL }) => {
  const joinCode = await setUpHome(page);
  await openBackups(page);
  await downloadBackup(page);
  const sam = await personInNewBrowser(browser, baseURL ?? "", "Sam");
  await joinWithCode(sam, joinCode, "Our place");

  await openBackups(sam);

  await expect(backupsPanel(sam)).toContainText("Downloaded by Alex");
  await expect(backupsPanel(sam)).toContainText("Only owners can download or restore backups");
  await expect(backupsPanel(sam).getByRole("button", { name: "Download backup" })).toHaveCount(0);
});
