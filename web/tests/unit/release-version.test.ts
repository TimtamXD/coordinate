import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

import { SCRIPTS } from "./support/your-copy";

const NEXT_VERSION = path.join(SCRIPTS, "next-version.sh");
const RELEASE_WORKFLOW = path.resolve(import.meta.dirname, "../../../.github/workflows/release.yml");

const nextVersion = (latest: string, title: string, labels = "") =>
  execFileSync("sh", [NEXT_VERSION, latest, title, labels]).toString().trim();

describe("numbering each release MAJOR.MINOR.BUG", () => {
  it.each([
    ["a new feature moves the middle number on and resets the last", "v0.4.2", "Ping someone now or later (#24)", "", "v0.5.0"],
    ["a fix moves only the last number on", "v0.4.2", "Fix the invite link on iPhone (#25)", "", "v0.4.3"],
    ["a change labelled bug moves only the last number on", "v0.4.2", "Invite links work on iPhone (#25)", "bug", "v0.4.3"],
    ["a change labelled major moves the first number on and resets the rest", "v0.4.2", "New way to store households (#30)", "major", "v1.0.0"],
    ["the first release ever starts from nothing", "", "One invite link (#23)", "", "v0.1.0"],
    ["a release numbered without the v still counts", "0.2.0", "One invite link (#23)", "", "v0.3.0"],
    ["numbers past 9 keep counting", "v1.9.10", "Fix the fridge list (#40)", "", "v1.9.11"],
  ])("%s", (_case, latest, title, labels, expected) => {
    const version = nextVersion(latest, title, labels);

    expect(version).toBe(expected);
  });

  it("refuses a latest release that isn't a version number, rather than guess", () => {
    const numbering = () => nextVersion("v1.2", "One invite link (#23)");

    expect(numbering).toThrow();
  });
});

describe("the release job", () => {
  const workflow = () => fs.readFileSync(RELEASE_WORKFLOW, "utf8");

  it("makes a release every time a change is merged into main", () => {
    expect(workflow()).toMatch(/push:\s*\n\s*branches: \[main\]/);
  });

  it("only runs in Coordinate's own repository, never in people's copies", () => {
    expect(workflow()).toContain("if: github.repository == 'timmytamz/coordinate'");
  });

  it("makes one release at a time, so two quick merges never get the same number", () => {
    expect(workflow()).toMatch(/concurrency:\s*\n\s*group: release\s*\n\s*cancel-in-progress: false/);
  });

  it("gets the code with git itself, because GitHub's checkout step can't read Coordinate's SHA-256 history", () => {
    expect(workflow()).not.toContain("actions/checkout");
  });

  it("attaches the ready-made apps to the release it just numbered", () => {
    expect(workflow()).toContain("tag_name: ${{ needs.number.outputs.tag }}");
  });
});
