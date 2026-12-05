import { defineConfig } from "@playwright/test";
import os from "node:os";
import type { Deployment } from "./tests/deployments/running-copy.types";

export const SHARED_HOME_HOST = "home.coordinate.test";
const browserPath = process.env.PLAYWRIGHT_CHROMIUM_PATH ?? "/opt/pw-browsers/chromium";

export default defineConfig<{ deployment: Deployment }>({
  testDir: "tests/e2e",
  fullyParallel: true,
  workers: Math.max(1, os.cpus().length - 1),
  timeout: 30_000,
  use: {
    launchOptions: { executablePath: browserPath, args: [`--host-resolver-rules=MAP ${SHARED_HOME_HOST} 127.0.0.1`] },
    trace: "off",
  },
  projects: [
    { name: "home", use: { deployment: "home" } },
    { name: "vercel", use: { deployment: "vercel" } },
    { name: "aws", use: { deployment: "aws" } },
  ],
});
