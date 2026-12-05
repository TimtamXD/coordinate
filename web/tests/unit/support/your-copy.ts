import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

export const SCRIPTS = path.resolve(import.meta.dirname, "../../../../scripts");

export function writeFiles(folder: string, files: Record<string, string>): void {
  Object.entries(files).forEach(([name, text]) => {
    fs.mkdirSync(path.dirname(path.join(folder, name)), { recursive: true });
    fs.writeFileSync(path.join(folder, name), text);
  });
}

export function gitIn(folder: string, ...args: string[]): string {
  return execFileSync("git", ["-c", "user.name=Tim", "-c", "user.email=tim@example.com", ...args], { cwd: folder }).toString().trim();
}

export function yourCopy(files: Record<string, string>): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "your-copy-"));
  writeFiles(folder, files);
  gitIn(folder, "init", "-q", "-b", "main");
  gitIn(folder, "add", "-A");
  gitIn(folder, "commit", "-q", "-m", "Deployed with Vercel");
  return folder;
}

export function latestCoordinate(files: Record<string, string>): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "latest-"));
  writeFiles(path.join(folder, "coordinate-main"), files);
  const tarball = path.join(folder, "main.tar.gz");
  execFileSync("tar", ["-czf", tarball, "-C", folder, "coordinate-main"]);
  return `file://${tarball}`;
}

export const read = (copy: string, name: string) => fs.readFileSync(path.join(copy, name), "utf8");
export const exists = (copy: string, name: string) => fs.existsSync(path.join(copy, name));
