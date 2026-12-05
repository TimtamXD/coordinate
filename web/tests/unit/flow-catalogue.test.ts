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
  it("lists every flow the design canvas shows, from signing up to feedback", () => {
    expect(USER_FLOWS.map((flow) => flow.id)).toEqual(expect.arrayContaining([
      "sign-up", "start-a-household", "plan-a-chore", "tick-off-and-undo", "add-food", "manage-household", "connect-grok", "send-feedback", "join-with-a-code",
    ]));
  });

  it("gives every flow a unique id", () => {
    expect(new Set(USER_FLOWS.map((flow) => flow.id)).size).toBe(USER_FLOWS.length);
  });

  it("names a step the way its screen on the canvas is titled", () => {
    expect(stepTitle(flowById("plan-a-chore"), 2)).toBe("Plan a chore 2 · Open the new chore form");
  });

  it.each(builtFlowIds)("has a browser journey that walks the %s flow", (flowId) => {
    expect(journeysText()).toMatch(new RegExp(`walkFlow\\(\\w+, "${flowId}"`));
  });
});

const SERVER = path.resolve(import.meta.dirname, "../../../server");

function serverToolNames(): string[] {
  const toolFolder = path.join(SERVER, "src/mcp");
  const toolFiles = fs.readdirSync(toolFolder).filter((file) => file.endsWith(".rs")).map((file) => fs.readFileSync(path.join(toolFolder, file), "utf8"));
  return toolFiles.flatMap((source) => [...source.matchAll(/tool\(\s*"([a-z_]+)"/g)].map((match) => match[1]));
}

const SERVER_TESTS = path.join(SERVER, "tests");
const agentTests = fs
  .readdirSync(SERVER_TESTS)
  .filter((file) => file.startsWith("agent_flows"))
  .map((file) => fs.readFileSync(path.join(SERVER_TESTS, file), "utf8"))
  .join("\n");
const builtFlows = USER_FLOWS.filter((flow) => flow.isBuilt);

describe("what an AI agent can do in each flow", () => {
  it.each(builtFlows.map((flow) => [flow.id, flow]))("says whether an agent can do the %s flow, or why only a person can", (_flowId, flow) => {
    expect("tools" in flow.agent ? flow.agent.tools.length : flow.agent.humanOnly.length).toBeGreaterThan(0);
  });

  it.each(builtFlows.filter((flow) => "tools" in flow.agent).map((flow) => [flow.id, flow]))("only names tools the agent really has for %s", (_flowId, flow) => {
    expect(serverToolNames()).toEqual(expect.arrayContaining("tools" in flow.agent ? flow.agent.tools : []));
  });

  it.each(builtFlows.filter((flow) => "tools" in flow.agent).map((flow) => [flow.id, flow]))("has a server test proving an agent can complete %s", (_flowId, flow) => {
    expect(agentTests).toContain(`async fn ${"tools" in flow.agent ? flow.agent.test : ""}()`);
  });
});
