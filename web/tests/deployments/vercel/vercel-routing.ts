import fs from "node:fs";
import path from "node:path";
import type { IncomingVisit, VercelDestination, VercelHeaderCondition, VercelRewrite, VercelSettings } from "./vercel-routing.types";

export const REPOSITORY_ROOT = path.resolve(import.meta.dirname, "../../../..");
const COORDINATE_FUNCTION = "/api/coordinate";
const FOLDER_INDEX = "index.html";
const ANY_REST_OF_PATH = /^\/:\w+\*$/;
const ONE_SEGMENT = /^:\w+$/;
const ANYTHING = "(.*)";

export function vercelSettings(): VercelSettings {
  return JSON.parse(fs.readFileSync(path.join(REPOSITORY_ROOT, "vercel.json"), "utf8"));
}

function patternPiece(piece: string): string {
  if (piece === ANYTHING) return ".*";
  if (ANY_REST_OF_PATH.test(piece)) return "(?:/.*)?";
  if (ONE_SEGMENT.test(piece)) return "[^/]+";
  return piece.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

export function sourcePattern(source: string): RegExp {
  const pieces = source.split(/(\/:\w+\*|:\w+|\(\.\*\))/).filter(Boolean);
  return new RegExp(`^${pieces.map(patternPiece).join("")}$`);
}

function headerMatches(visit: IncomingVisit, condition: VercelHeaderCondition): boolean {
  const value = visit.headers[condition.key.toLowerCase()];
  return value !== undefined && new RegExp(`^(?:${condition.value})$`).test(value);
}

function rewriteApplies(rewrite: VercelRewrite, visit: IncomingVisit, pathOnly: string): boolean {
  const conditions = rewrite.has ?? [];
  return sourcePattern(rewrite.source).test(pathOnly) && conditions.every((condition) => headerMatches(visit, condition));
}

function siteFileFor(pathOnly: string): string {
  return pathOnly.endsWith("/") ? `${pathOnly}${FOLDER_INDEX}` : pathOnly;
}

function destinationFor(target: string, siteFiles: ReadonlySet<string>): VercelDestination {
  if (target === COORDINATE_FUNCTION) return { kind: "function" };
  const file = siteFileFor(target);
  return siteFiles.has(file) ? { kind: "site-file", file } : { kind: "not-found" };
}

export function whereVercelSends(visit: IncomingVisit, siteFiles: ReadonlySet<string>, settings = vercelSettings()): VercelDestination {
  const pathOnly = visit.path.split("?")[0];
  if (siteFiles.has(siteFileFor(pathOnly))) return { kind: "site-file", file: siteFileFor(pathOnly) };
  const rewrite = settings.rewrites.find((candidate) => rewriteApplies(candidate, visit, pathOnly));
  return rewrite ? destinationFor(rewrite.destination, siteFiles) : destinationFor(pathOnly, siteFiles);
}
