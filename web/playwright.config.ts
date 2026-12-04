import { defineConfig } from "@playwright/test";
import os from "node:os";

const browserPath = process.env.PLAYWRIGHT_CHROMIUM_PATH ?? "/opt/pw-browsers/chromium";

export default defineConfig({
  testDir: "tests/e2e",
  fullyParallel: true,
  workers: Math.max(1, os.cpus().length - 1),
  timeout: 30_000,
  use: {
    launchOptions: { executablePath: browserPath },
    trace: "off",
  },
});
