import { expect, joinWithCode, personInNewBrowser, setUpHome, signUp, startHouseholdNamed, test } from "./household-fixture";
import { walkFlow } from "./flows/walkFlow";
import type { Page } from "@playwright/test";

const JOIN_CODE_SHAPE = /^\d{4} \d{4}$/;

function peoplePanel(page: Page) {
  return page.getByRole("region", { name: "People in Our place" });
}

async function openPeople(page: Page): Promise<void> {
  await page.getByRole("link", { name: "People & agents" }).click();
  await expect(peoplePanel(page)).toBeVisible();
}

test("starting a household gives a join code to share, then opens the household", async ({ page }) => {
  await signUp(page);

  await walkFlow(page, "start-a-household", [
    async () => {
      await page.getByRole("button", { name: "Start" }).click();
      await expect(page.getByRole("heading", { name: "Name your household" })).toBeVisible();
    },
    async () => {
      await page.getByLabel("Household name").fill("Our place");
    },
    async () => {
      await page.getByRole("button", { name: "Start household" }).click();
      await expect(page.getByRole("heading", { name: "Our place is ready" })).toBeVisible();
      await expect(page.getByLabel("Join code")).toHaveText(JOIN_CODE_SHAPE);
    },
    async () => {
      await page.getByRole("button", { name: "Go to Our place" }).click();
      await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Our place");
      await expect(page.getByText("No chores yet")).toBeVisible();
    },
  ]);
});

test("joining with a code, after a mistyped one is refused", async ({ page, browser, baseURL }) => {
  const joinCode = await setUpHome(page);
  const sam = await personInNewBrowser(browser, baseURL ?? "", "Sam");

  await walkFlow(sam, "join-with-a-code", [
    async () => {
      await sam.getByRole("button", { name: "Join" }).click();
      await expect(sam.getByRole("heading", { name: "Join a household" })).toBeVisible();
    },
    async () => {
      await sam.getByLabel("8-digit code").fill("1234 5678");
    },
    async () => {
      await sam.getByRole("button", { name: "Join", exact: true }).click();
      await expect(sam.getByRole("alert")).toContainText("That code doesn't open a household");
    },
    async () => {
      await sam.getByLabel("8-digit code").fill(joinCode);
      await sam.getByRole("button", { name: "Join", exact: true }).click();
      await expect(sam.getByRole("heading", { name: "You're in Our place" })).toBeVisible();
      await sam.getByRole("button", { name: "Go to Our place" }).click();
      await expect(sam.getByRole("navigation", { name: "Main" })).toContainText("Our place");
    },
  ]);
});

test("an owner sees everyone, removes someone, makes a new code and switches household", async ({ page, browser, baseURL }) => {
  const joinCode = await setUpHome(page);
  const sam = await personInNewBrowser(browser, baseURL ?? "", "Sam");
  await joinWithCode(sam, joinCode, "Our place");

  await walkFlow(page, "manage-household", [
    async () => {
      await openPeople(page);
      await expect(peoplePanel(page)).toContainText("Alex (you)");
      await expect(peoplePanel(page)).toContainText("Sam");
    },
    async () => {
      await peoplePanel(page).getByRole("button", { name: "Remove Sam…" }).click();
      await page.getByRole("dialog", { name: "Remove Sam from Our place?" }).getByRole("button", { name: "Remove Sam" }).click();
      await expect(peoplePanel(page)).not.toContainText("Sam");
    },
    async () => {
      await page.getByRole("button", { name: "New code…" }).click();
      await page.getByRole("dialog", { name: "Make a new join code?" }).getByRole("button", { name: "Make new code" }).click();
      await expect(page.getByLabel("Join code")).toHaveText(JOIN_CODE_SHAPE);
      await expect(page.getByLabel("Join code")).not.toHaveText(joinCode);
    },
    async () => {
      await page.getByRole("button", { name: "Switch household" }).click();
      await page.getByRole("button", { name: "Start or join another" }).click();
      await startHouseholdNamed(page, "Beach house");
      await page.getByRole("button", { name: "Switch household" }).click();
      await page.getByRole("menuitem", { name: /Our place/ }).click();
      await expect(page.getByRole("navigation", { name: "Main" })).toContainText("Our place");
    },
  ]);
});

test("a member leaves, the only owner must hand over first, and someone removed is told", async ({ page, browser, baseURL }) => {
  const joinCode = await setUpHome(page);
  const sam = await personInNewBrowser(browser, baseURL ?? "", "Sam");
  await joinWithCode(sam, joinCode, "Our place");
  const jordan = await personInNewBrowser(browser, baseURL ?? "", "Jordan");
  await joinWithCode(jordan, joinCode, "Our place");

  await walkFlow(jordan, "leave-household", [
    async () => {
      await openPeople(jordan);
      await expect(jordan.getByRole("button", { name: "Leave…" })).toBeVisible();
      await expect(peoplePanel(jordan).getByRole("button", { name: /Remove/ })).toHaveCount(0);
    },
    async () => {
      await jordan.getByRole("button", { name: "Leave…" }).click();
      await jordan.getByRole("dialog", { name: "Leave Our place?" }).getByRole("button", { name: "Leave Our place" }).click();
      await expect(jordan.getByRole("heading", { name: "Hi Jordan. Where do you live?" })).toBeVisible();
    },
    async () => {
      await openPeople(page);
      await page.getByRole("button", { name: "Leave…" }).click();
      await expect(page.getByRole("dialog", { name: "Hand over first" })).toContainText("You're the only owner of Our place");
      await page.getByRole("button", { name: "Cancel" }).click();
    },
    async () => {
      await peoplePanel(page).getByRole("button", { name: "Remove Sam…" }).click();
      await page.getByRole("dialog", { name: "Remove Sam from Our place?" }).getByRole("button", { name: "Remove Sam" }).click();
      await sam.getByRole("link", { name: "Chores" }).click();
      await expect(sam.getByRole("heading", { name: "You're no longer in Our place" })).toBeVisible();
    },
  ]);
});
