import { test as base, expect } from "@playwright/test";
import crypto from "node:crypto";
import { freePort, waitUntilAnswering } from "../local-processes";
import { DATA_FOLDER, docker, IMAGE, PORT_INSIDE } from "./docker";
import type { HomeServer, HomeServerOptions } from "./home-server.types";

const GRACE_SECONDS = "5";
const SHARED = { isSharedOnNetwork: true };
const STARTED_LINE = "Coordinate is running at";
const START_WAIT_MILLISECONDS = 15_000;

async function startHomeServer(options: HomeServerOptions): Promise<HomeServer> {
  const name = `coordinate-test-${crypto.randomUUID()}`;
  const port = await freePort();
  const address = `http://localhost:${port}`;
  const sharing = options.isSharedOnNetwork ? ["--share"] : [];
  const answers = () => waitUntilAnswering(address);
  const runsOnTheData = () => docker("run", "--detach", "--init", "--name", name, "--publish", `127.0.0.1:${port}:${PORT_INSIDE}`, "--volume", `${name}:${DATA_FOLDER}`, IMAGE, ...sharing);
  docker("volume", "create", name);
  runsOnTheData();
  if (options.isSharedOnNetwork) await answers();
  return {
    address,
    restarts: async () => {
      docker("stop", "--time", GRACE_SECONDS, name);
      docker("rm", name);
      runsOnTheData();
      await answers();
    },
    losesPower: async () => {
      docker("kill", "--signal", "KILL", name);
      docker("start", name);
      await answers();
    },
    hasStarted: async () => {
      await expect.poll(() => docker("logs", name), { timeout: START_WAIT_MILLISECONDS }).toContain(STARTED_LINE);
    },
    stop: () => {
      docker("rm", "--force", "--volumes", name);
      docker("volume", "rm", "--force", name);
    },
  };
}

export const test = base.extend<{ homeServer: HomeServer; startHomeServer: (options: HomeServerOptions) => Promise<HomeServer> }>({
  startHomeServer: async ({}, use) => {
    const started: HomeServer[] = [];
    await use(async (options) => {
      const server = await startHomeServer(options);
      started.push(server);
      return server;
    });
    started.forEach((server) => server.stop());
  },
  homeServer: async ({ startHomeServer: start }, use) => {
    await use(await start(SHARED));
  },
  baseURL: async ({ homeServer }, use) => {
    await use(homeServer.address);
  },
});

export { expect };
