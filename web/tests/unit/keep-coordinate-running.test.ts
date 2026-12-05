import fs from "node:fs";
import path from "node:path";

import { addressesCalled, copyOnGitHub, keepCoordinateRunning, latestOnGitHub } from "./support/keep-running";
import { latestCoordinate } from "./support/your-copy";

const WORKFLOW = path.resolve(import.meta.dirname, "../../../.github/workflows/keep-coordinate-running.yml");
const SEND_DUE = "https://coordinate-home.vercel.app/api/reminders/send-due";

describe("keeping your copy of Coordinate running, with nothing to set up", () => {
  it("sends due reminders to the address Vercel put on your copy's GitHub page", () => {
    const target = copyOnGitHub({ "README.md": "same" });

    keepCoordinateRunning(target, { source: latestCoordinate({ "README.md": "same" }), homepage: "https://coordinate-home.vercel.app/" });

    expect(addressesCalled(target)).toEqual([SEND_DUE]);
  });

  it("uses your own address instead when you've given one", () => {
    const target = copyOnGitHub({ "README.md": "same" });

    keepCoordinateRunning(target, {
      source: latestCoordinate({ "README.md": "same" }),
      homepage: "https://coordinate-home.vercel.app",
      address: "https://home.example.com",
    });

    expect(addressesCalled(target)).toEqual(["https://home.example.com/api/reminders/send-due"]);
  });

  it("gets the latest Coordinate and hands it to Vercel", () => {
    const target = copyOnGitHub({ "README.md": "old" });

    keepCoordinateRunning(target, { source: latestCoordinate({ "README.md": "new" }), homepage: "https://coordinate-home.vercel.app" });

    expect(latestOnGitHub(target)).toBe("Get the latest Coordinate");
  });

  it("still gets updates when the site is down, so an update can fix it", () => {
    const target = copyOnGitHub({ "README.md": "old" });

    keepCoordinateRunning(target, {
      source: latestCoordinate({ "README.md": "new" }),
      homepage: "https://coordinate-home.vercel.app",
      siteIsDown: true,
    });

    expect(latestOnGitHub(target)).toBe("Get the latest Coordinate");
  });

  it("still gets updates when your copy has no address yet", () => {
    const target = copyOnGitHub({ "README.md": "old" });

    const said = keepCoordinateRunning(target, { source: latestCoordinate({ "README.md": "new" }) });

    expect([addressesCalled(target), latestOnGitHub(target), said]).toEqual([[], "Get the latest Coordinate", expect.stringContaining("no address")]);
  });

  it("leaves your copy as it is when you've turned automatic updates off, but still sends reminders", () => {
    const target = copyOnGitHub({ "README.md": "old" });

    keepCoordinateRunning(target, {
      source: latestCoordinate({ "README.md": "new" }),
      homepage: "https://coordinate-home.vercel.app",
      automaticUpdates: "off",
    });

    expect([latestOnGitHub(target), addressesCalled(target)]).toEqual(["Deployed with Vercel", [SEND_DUE]]);
  });

  it("sends nothing to Vercel when your copy is already up to date", () => {
    const target = copyOnGitHub({ "README.md": "same" });

    keepCoordinateRunning(target, { source: latestCoordinate({ "README.md": "same" }), homepage: "https://coordinate-home.vercel.app" });

    expect(latestOnGitHub(target)).toBe("Deployed with Vercel");
  });
});

describe("the job on GitHub that keeps your copy running", () => {
  const workflow = () => fs.readFileSync(WORKFLOW, "utf8");

  it("runs every half hour, which stays inside GitHub's free minutes for a private copy, and whenever you press Run", () => {
    expect(workflow()).toMatch(/cron: "\*\/30 \* \* \* \*"[\s\S]*workflow_dispatch:/);
  });

  it("never runs in Coordinate's own repository", () => {
    expect(workflow()).toContain("if: github.repository != 'timmytamz/coordinate'");
  });

  it("hands all the work to a script, because GitHub stops a copy's jobs from changing themselves", () => {
    expect(workflow()).toContain("run: sh scripts/keep-coordinate-running.sh");
  });

  it("signs each update as the copy's owner, because Vercel blocks deploys from people it doesn't know", () => {
    expect(workflow()).toContain("GIT_AUTHOR_EMAIL: ${{ github.repository_owner_id }}+${{ github.repository_owner }}@users.noreply.github.com");
  });

  it("lets the script look up the copy's own address", () => {
    expect(workflow()).toContain("GH_TOKEN: ${{ github.token }}");
  });
});
