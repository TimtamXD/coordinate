import { execFileSync } from "node:child_process";
import path from "node:path";

import { SCRIPTS, exists, latestCoordinate, read, yourCopy } from "./support/your-copy";

const UPDATE_SCRIPT = path.join(SCRIPTS, "get-coordinate-updates.sh");

function getUpdates(copy: string, source: string, authorEmail = "updates@example.com"): string {
  const env = { ...process.env, GIT_AUTHOR_NAME: "Coordinate updates", GIT_AUTHOR_EMAIL: authorEmail, GIT_COMMITTER_NAME: "Coordinate updates", GIT_COMMITTER_EMAIL: authorEmail };
  return execFileSync("sh", [UPDATE_SCRIPT, source], { cwd: copy, env }).toString();
}

describe("getting the latest Coordinate into your own deployed copy", () => {
  it("brings in changed and new files and drops ones Coordinate no longer has", () => {
    const copy = yourCopy({ "README.md": "old", "old-file.txt": "gone soon" });

    getUpdates(copy, latestCoordinate({ "README.md": "new", "new-file.txt": "hello" }));

    expect([read(copy, "README.md"), exists(copy, "old-file.txt"), read(copy, "new-file.txt")]).toEqual(["new", false, "hello"]);
  });

  it("saves the update as one change, so Vercel deploys it", () => {
    const copy = yourCopy({ "README.md": "old" });

    getUpdates(copy, latestCoordinate({ "README.md": "new" }));

    expect(execFileSync("git", ["log", "-1", "--format=%s"], { cwd: copy }).toString().trim()).toBe("Get the latest Coordinate");
  });

  it("leaves your copy's own automatic jobs alone, because GitHub won't let them change themselves", () => {
    const copy = yourCopy({ ".github/workflows/get-coordinate-updates.yml": "yours" });

    getUpdates(copy, latestCoordinate({ ".github/workflows/get-coordinate-updates.yml": "newer", ".github/workflows/other.yml": "other" }));

    expect([read(copy, ".github/workflows/get-coordinate-updates.yml"), exists(copy, ".github/workflows/other.yml")]).toEqual(["yours", false]);
  });

  it("does nothing when your copy is already up to date", () => {
    const copy = yourCopy({ "README.md": "same" });

    const said = getUpdates(copy, latestCoordinate({ "README.md": "same" }));

    expect(said).toContain("Already up to date");
  });

  it.each([
    ["an error message instead of an address", '{"message":"This GitHub API path is not available"}+tim@users.noreply.github.com'],
    ["a blank address", "+tim@users.noreply.github.com"],
    ["no @ at all", "tim.example.com"],
  ])("refuses to sign an update with %s, because Vercel blocks deploys it can't match to a person", (_case, badEmail) => {
    const copy = yourCopy({ "README.md": "old" });

    const update = () => getUpdates(copy, latestCoordinate({ "README.md": "new" }), badEmail);

    expect(update).toThrow();
    expect(read(copy, "README.md")).toBe("old");
  });
});
