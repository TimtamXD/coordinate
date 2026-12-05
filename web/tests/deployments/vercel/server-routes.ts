import fs from "node:fs";
import path from "node:path";
import { REPOSITORY_ROOT } from "./vercel-routing";

const SERVER_SOURCE = path.join(REPOSITORY_ROOT, "server/src");
const ROUTE_DECLARATION = /\.route\(\s*"([^"]+)"/g;
const ROUTE_PARAMETER = /\{(\w+)\}/g;

function rustFilesIn(folder: string): string[] {
  return fs.readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const entryPath = path.join(folder, entry.name);
    if (entry.isDirectory()) return rustFilesIn(entryPath);
    return entry.name.endsWith(".rs") ? [entryPath] : [];
  });
}

function routeTemplatesIn(file: string): string[] {
  return [...fs.readFileSync(file, "utf8").matchAll(ROUTE_DECLARATION)].map((declaration) => declaration[1]);
}

export function serverRouteSamples(): string[] {
  const templates = new Set(rustFilesIn(SERVER_SOURCE).flatMap(routeTemplatesIn));
  return [...templates].sort().map((template) => template.replace(ROUTE_PARAMETER, "sample-$1"));
}
