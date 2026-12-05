import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { freePort, temporaryFolder, waitUntilAnswering } from "../local-processes";
import type { RunningCopy } from "../running-copy.types";
import { REPOSITORY_ROOT, vercelSettings, whereVercelSends } from "./vercel-routing";
import type { VercelSettings } from "./vercel-routing.types";

const FUNCTION_BINARY = process.env.COORDINATE_FUNCTION_BINARY ?? path.join(REPOSITORY_ROOT, "target/function-test/coordinate");
const VISITOR_ADDRESS = "127.0.0.1";
const CONTENT_TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript",
  ".css": "text/css",
  ".json": "application/json",
  ".webmanifest": "application/manifest+json",
  ".png": "image/png",
  ".woff": "font/woff",
  ".woff2": "font/woff2",
};

function builtSiteFiles(siteFolder: string, folder = siteFolder): string[] {
  return fs.readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const entryPath = path.join(folder, entry.name);
    if (entry.isDirectory()) return builtSiteFiles(siteFolder, entryPath);
    return [`/${path.relative(siteFolder, entryPath).split(path.sep).join("/")}`];
  });
}

function asVercelForwardsIt(request: http.IncomingMessage): http.OutgoingHttpHeaders {
  return { ...request.headers, "x-real-ip": VISITOR_ADDRESS, "x-forwarded-for": VISITOR_ADDRESS, "x-forwarded-proto": "http" };
}

function passToFunction(request: http.IncomingMessage, response: http.ServerResponse, functionPort: number): void {
  const forwarded = http.request(
    { host: VISITOR_ADDRESS, port: functionPort, method: request.method, path: request.url, headers: asVercelForwardsIt(request) },
    (answer) => {
      response.writeHead(answer.statusCode ?? 502, answer.headers);
      answer.pipe(response);
    },
  );
  forwarded.on("error", () => response.writeHead(502).end("The Coordinate function did not answer"));
  request.pipe(forwarded);
}

function serveSiteFile(response: http.ServerResponse, siteFolder: string, file: string): void {
  response.writeHead(200, { "content-type": CONTENT_TYPES[path.extname(file)] ?? "application/octet-stream" });
  fs.createReadStream(path.join(siteFolder, file)).pipe(response);
}

function standInFor(settings: VercelSettings, functionPort: number): http.Server {
  const siteFolder = path.join(REPOSITORY_ROOT, settings.outputDirectory);
  const siteFiles = new Set(builtSiteFiles(siteFolder));
  return http.createServer((request, response) => {
    const destination = whereVercelSends({ path: request.url ?? "/", headers: request.headers as Record<string, string> }, siteFiles, settings);
    if (destination.kind === "function") return passToFunction(request, response, functionPort);
    if (destination.kind === "site-file") return serveSiteFile(response, siteFolder, destination.file);
    response.writeHead(404).end("Not found");
  });
}

export async function startVercelCopy(): Promise<RunningCopy> {
  const [functionPort, sitePort] = [await freePort(), await freePort()];
  const databaseFolder = temporaryFolder("vercel");
  const environment = { PATH: process.env.PATH, VERCEL_DEV_PORT: String(functionPort), TURSO_DATABASE_URL: `file:${path.join(databaseFolder, "household.db")}` };
  const coordinateFunction = spawn(FUNCTION_BINARY, [], { env: environment, stdio: "ignore" });
  const site = standInFor(vercelSettings(), functionPort).listen(sitePort, VISITOR_ADDRESS);
  const address = `http://localhost:${sitePort}`;
  await waitUntilAnswering(address);
  return {
    address,
    stop: () => {
      site.close();
      coordinateFunction.kill();
      fs.rmSync(databaseFolder, { recursive: true, force: true });
    },
  };
}
