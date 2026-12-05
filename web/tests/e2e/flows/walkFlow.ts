import { test, type Page } from "@playwright/test";
import { flowById, stepTitle } from "./catalogue";
import { captureScreen } from "./captureScreen";

export type FlowStep = () => Promise<void>;

export async function walkFlow(page: Page, flowId: string, steps: FlowStep[]): Promise<void> {
  const flow = flowById(flowId);
  if (steps.length !== flow.steps.length) throw new Error(`${flow.name} has ${flow.steps.length} screens on the canvas but the journey walks ${steps.length}`);
  for (const [index, step] of steps.entries()) {
    await test.step(stepTitle(flow, index + 1), async () => {
      await step();
      await captureScreen(page, flow, index + 1);
    });
  }
}
