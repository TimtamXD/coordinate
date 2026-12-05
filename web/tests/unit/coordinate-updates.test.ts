import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const UPDATE_SCRIPT = path.resolve(import.meta.dirname, "../../../scripts/get-coordinate-updates.sh");
const WORKFLOW = path.resolve(import.meta.dirname, "../../../.github/workflows/get-coordinate-updates.yml");

function writeFiles(folder: string, files: Record<string, string>): void {
  Object.entries(files).forEach(([name, text]) => {
    fs.mkdirSync(path.dirname(path.join(folder, name)), { recursive: true });
    fs.writeFileSync(path.join(folder, name), text);
  });
}

function yourCopy(files: Record<string, string>): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "your-copy-"));
  writeFiles(folder, files);
  const git = (...args: string[]) => execFileSync("git", args, { cwd: folder });
  git("init", "-q");
  git("-c", "user.name=Tim", "-c", "user.email=tim@example.com", "add", "-A");
  git("-c", "user.name=Tim", "-c", "user.email=tim@example.com", "commit", "-q", "-m", "Deployed with Vercel");
  return folder;
}

function latestCoordinate(files: Record<string, string>): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "latest-"));
  writeFiles(path.join(folder, "coordinate-main"), files);
  const tarball = path.join(folder, "main.tar.gz");
  execFileSync("tar", ["-czf", tarball, "-C", folder, "coordinate-main"]);
  return `file://${tarball}`;
}

function getUpdates(copy: string, source: string, authorEmail = "updates@example.com"): string {
  const env = { ...process.env, GIT_AUTHOR_NAME: "Coordinate updates", GIT_AUTHOR_EMAIL: authorEmail, GIT_COMMITTER_NAME: "Coordinate updates", GIT_COMMITTER_EMAIL: authorEmail };
  return execFileSync("sh", [UPDATE_SCRIPT, source], { cwd: copy, env }).toString();
}

const read = (copy: string, name: string) => fs.readFileSync(path.join(copy, name), "utf8");
const exists = (copy: string, name: string) => fs.existsSync(path.join(copy, name));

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

describe("the daily job that keeps your copy up to date", () => {
  const workflow = () => fs.readFileSync(WORKFLOW, "utf8");

  it("runs every day and whenever you press Run", () => {
    expect(workflow()).toMatch(/schedule:[\s\S]*cron:[\s\S]*workflow_dispatch:/);
  });

  it("never runs in Coordinate's own repository", () => {
    expect(workflow()).toContain("if: github.repository != 'timmytamz/coordinate'");
  });

  it("signs each update as the copy's owner, because Vercel blocks deploys from people it doesn't know", () => {
    expect(workflow()).toContain("GIT_AUTHOR_EMAIL: ${{ github.repository_owner_id }}+${{ github.repository_owner }}@users.noreply.github.com");
  });

  it("pushes the update to main so Vercel deploys it", () => {
    expect(workflow()).toContain("git push origin HEAD:main");
  });
});
