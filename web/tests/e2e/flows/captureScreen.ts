import type { Page } from "@playwright/test";
import fs from "node:fs";
import path from "node:path";
import type { UserFlow } from "./catalogue.types";
import { stepTitle } from "./catalogue";

function freezeWhatWasTyped(): { html: string; height: number } {
  document.querySelectorAll("input, textarea").forEach((field) => {
    const input = field as HTMLInputElement;
    if (input.type === "radio" || input.type === "checkbox") input.toggleAttribute("checked", input.checked);
    else if (field instanceof HTMLTextAreaElement) field.textContent = field.value;
    else input.setAttribute("value", input.value);
  });
  return { html: document.body.innerHTML, height: document.documentElement.scrollHeight };
}

export async function captureScreen(page: Page, flow: UserFlow, stepNumber: number): Promise<void> {
  const folder = process.env.CAPTURE_FLOWS;
  if (!folder) return;
  await page.waitForLoadState("networkidle").catch(() => undefined);
  const screen = await page.evaluate(freezeWhatWasTyped);
  const capture = { flowId: flow.id, flowName: flow.name, stepNumber, title: stepTitle(flow, stepNumber), width: page.viewportSize()?.width, ...screen };
  fs.mkdirSync(folder, { recursive: true });
  fs.writeFileSync(path.join(folder, `${flow.id}-${stepNumber}.json`), JSON.stringify(capture));
}
