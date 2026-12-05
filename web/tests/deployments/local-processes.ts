import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";

const ANSWER_ATTEMPTS = 200;
const ANSWER_WAIT_MILLISECONDS = 50;

export async function freePort(): Promise<number> {
  return new Promise((resolve) => {
    const probe = net.createServer().listen(0, "127.0.0.1", () => {
      const { port } = probe.address() as net.AddressInfo;
      probe.close(() => resolve(port));
    });
  });
}

export async function waitUntilAnswering(address: string): Promise<void> {
  for (let attempt = 0; attempt < ANSWER_ATTEMPTS; attempt += 1) {
    const answered = await fetch(`${address}/api/status`).then((response) => response.ok).catch(() => false);
    if (answered) return;
    await new Promise((resolve) => setTimeout(resolve, ANSWER_WAIT_MILLISECONDS));
  }
  throw new Error(`Coordinate never answered at ${address}`);
}

export function temporaryFolder(purpose: string): string {
  return fs.mkdtempSync(path.join(os.tmpdir(), `coordinate-${purpose}-`));
}
