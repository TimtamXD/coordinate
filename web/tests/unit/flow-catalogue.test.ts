import fs from "node:fs";
import path from "node:path";
import { flowById, stepTitle, USER_FLOWS } from "../e2e/flows/catalogue";

const JOURNEYS_FOLDER = path.resolve(import.meta.dirname, "../e2e");

function journeysText(): string {
  return fs
    .readdirSync(JOURNEYS_FOLDER)
    .filter((file) => file.endsWith(".spec.ts"))
    .map((file) => fs.readFileSync(path.join(JOURNEYS_FOLDER, file), "utf8"))
    .join("\n");
}

const builtFlowIds = USER_FLOWS.filter((flow) => flow.isBuilt).map((flow) => flow.id);

describe("the catalogue of user flows that the design canvas and the browser tests share", () => {
  it("lists every flow the design canvas shows, from first run to feedback", () => {
    expect(USER_FLOWS.map((flow) => flow.id)).toEqual(expect.arrayContaining([
      "set-up-a-home", "plan-a-chore", "tick-off-and-undo", "add-food", "invite-someone", "connect-grok", "send-feedback", "sign-up", "join-with-a-code",
    ]));
  });

  it("gives every flow a unique id", () => {
    expect(new Set(USER_FLOWS.map((flow) => flow.id)).size).toBe(USER_FLOWS.length);
  });

  it("names a step the way its screen on the canvas is titled", () => {
    expect(stepTitle(flowById("plan-a-chore"), 2)).toBe("Plan a chore 2 · Open the new chore form");
  });

  it.each(builtFlowIds)("has a browser journey that walks the %s flow", (flowId) => {
    expect(journeysText()).toContain(`walkFlow(page, "${flowId}"`);
  });
});
