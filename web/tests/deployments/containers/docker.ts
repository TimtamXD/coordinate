import { execFileSync } from "node:child_process";
import crypto from "node:crypto";
import { REPOSITORY_ROOT } from "../vercel/vercel-routing";

export const IMAGE = `coordinate-self-hosted-test:${crypto.createHash("sha256").update(REPOSITORY_ROOT).digest("hex").slice(0, 12)}`;
export const DATA_FOLDER = "/home/coordinate/data";
export const PORT_INSIDE = 7420;

export function docker(...words: string[]): string {
  return execFileSync("docker", words, { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"] }).trim();
}
