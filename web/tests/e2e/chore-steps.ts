import type { Page } from "@playwright/test";

export function todayAt(time: string): string {
  return `${new Date().toISOString().slice(0, 10)}T${time}`;
}

export async function addChore(page: Page, title: string, when?: string): Promise<void> {
  await page.getByRole("link", { name: "Chores" }).click();
  await page.getByRole("button", { name: "New chore" }).click();
  await page.getByLabel("Chore", { exact: true }).fill(title);
  if (when) await page.getByLabel("When").fill(when);
  await page.getByRole("button", { name: "Add chore" }).click();
}
