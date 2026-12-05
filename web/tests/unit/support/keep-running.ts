import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { SCRIPTS, gitIn, yourCopy } from "./your-copy";

const KEEP_RUNNING_SCRIPT = path.join(SCRIPTS, "keep-coordinate-running.sh");
const REAL_CURL = execFileSync("sh", ["-c", "command -v curl"]).toString().trim();
const OWNER_EMAIL = "23409123+timmytamz@users.noreply.github.com";

export interface KeepRunningSettings {
  source: string;
  address?: string;
  homepage?: string;
  automaticUpdates?: string;
  siteIsDown?: boolean;
}

export interface CopyOnGitHub {
  copy: string;
  github: string;
  scratch: string;
}

export function copyOnGitHub(files: Record<string, string>): CopyOnGitHub {
  const copy = yourCopy(files);
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), "scratch-"));
  const github = path.join(scratch, "github.git");
  execFileSync("git", ["init", "-q", "--bare", "-b", "main", github]);
  gitIn(copy, "remote", "add", "origin", github);
  gitIn(copy, "push", "-q", "origin", "main");
  return { copy, github, scratch };
}

function writeTool(tools: string, name: string, script: string): void {
  fs.writeFileSync(path.join(tools, name), `#!/bin/sh\n${script}\n`, { mode: 0o755 });
}

function fakeGitHubAndSite(target: CopyOnGitHub, settings: KeepRunningSettings): string {
  const tools = fs.mkdtempSync(path.join(target.scratch, "tools-"));
  const siteAnswer = settings.siteIsDown ? 7 : 0;
  writeTool(tools, "gh", `echo "${settings.homepage ?? ""}"`);
  writeTool(
    tools,
    "curl",
    `for argument in "$@"; do case "$argument" in *send-due*) echo "$argument" >> "${siteCallsFile(target)}"; exit ${siteAnswer};; esac; done\nexec "${REAL_CURL}" "$@"`,
  );
  return tools;
}

const siteCallsFile = (target: CopyOnGitHub) => path.join(target.scratch, "site-calls.txt");

export function addressesCalled(target: CopyOnGitHub): string[] {
  const calls = siteCallsFile(target);
  return fs.existsSync(calls) ? fs.readFileSync(calls, "utf8").trim().split("\n") : [];
}

export function keepCoordinateRunning(target: CopyOnGitHub, settings: KeepRunningSettings): string {
  const tools = fakeGitHubAndSite(target, settings);
  const env = {
    ...process.env,
    PATH: `${tools}:${process.env.PATH}`,
    GITHUB_REPOSITORY: "timmytamz/coordinate-home",
    COORDINATE_SOURCE: settings.source,
    COORDINATE_ADDRESS: settings.address ?? "",
    COORDINATE_AUTOMATIC_UPDATES: settings.automaticUpdates ?? "",
    GIT_AUTHOR_NAME: "timmytamz",
    GIT_AUTHOR_EMAIL: OWNER_EMAIL,
    GIT_COMMITTER_NAME: "timmytamz",
    GIT_COMMITTER_EMAIL: OWNER_EMAIL,
  };
  return execFileSync("sh", [KEEP_RUNNING_SCRIPT], { cwd: target.copy, env }).toString();
}

export const latestOnGitHub = (target: CopyOnGitHub) =>
  execFileSync("git", ["--git-dir", target.github, "log", "-1", "--format=%s", "main"]).toString().trim();
