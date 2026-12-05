import fs from "node:fs";
import path from "node:path";

const WORKFLOW = path.resolve(import.meta.dirname, "../../../.github/workflows/send-due-reminders.yml");
const VERCEL_SETTINGS = path.resolve(import.meta.dirname, "../../../vercel.json");

describe("sending due reminders from a cloud copy, where Vercel's free plan only wakes once a day", () => {
  it("asks the copy to send due reminders every five minutes", () => {
    const workflow = fs.readFileSync(WORKFLOW, "utf8");

    expect(workflow).toMatch(/cron: "\*\/5 \* \* \* \*"/);
  });

  it("calls the copy's own send-due address, taken from a repository variable", () => {
    const workflow = fs.readFileSync(WORKFLOW, "utf8");

    expect(workflow).toContain("${COORDINATE_ADDRESS%/}/api/reminders/send-due");
  });

  it("does nothing in copies that haven't said where they live", () => {
    const workflow = fs.readFileSync(WORKFLOW, "utf8");

    expect(workflow).toContain("if: vars.COORDINATE_ADDRESS != ''");
  });

  it("gives the job no write access to the repository", () => {
    const workflow = fs.readFileSync(WORKFLOW, "utf8");

    expect(workflow).toContain("permissions: {}");
  });

  it("serves the phone app files as files rather than the dashboard page", () => {
    const settings = JSON.parse(fs.readFileSync(VERCEL_SETTINGS, "utf8")) as { headers?: { source: string }[] };

    expect(settings.headers?.map((rule) => rule.source)).toEqual(expect.arrayContaining(["/sw.js"]));
  });
});
