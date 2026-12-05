import { whereVercelSends } from "../deployments/vercel/vercel-routing";
import { serverRouteSamples } from "../deployments/vercel/server-routes";

const BUILT_SITE = new Set(["/index.html", "/sw.js", "/manifest.webmanifest", "/assets/index-abc123.js", "/icon-192.png"]);
const AI_APP_HEADERS = { accept: "application/json, text/event-stream", "content-type": "application/json" };
const BROWSER_HEADERS = { accept: "text/html,application/xhtml+xml" };

function visit(path: string, headers: Record<string, string> = BROWSER_HEADERS) {
  return whereVercelSends({ path, headers }, BUILT_SITE);
}

describe("finding every address the Coordinate server answers", () => {
  it("finds the server's addresses in its source code", () => {
    expect(serverRouteSamples()).toEqual(expect.arrayContaining(["/api/status", "/mcp", "/oauth/token", "/api/chores/sample-chore_id/done"]));
  });
});

describe("on Vercel, the cloud copy", () => {
  it.each(serverRouteSamples())("sends %s to the Coordinate function", (path) => {
    expect(visit(path, AI_APP_HEADERS)).toEqual({ kind: "function" });
  });

  it.each(["/", "/chores", "/fridge", "/people", "/feedback", "/notifications", "/oauth/authorize?client_id=grok"])(
    "shows the dashboard at %s",
    (path) => {
      expect(visit(path)).toEqual({ kind: "site-file", file: "/index.html" });
    },
  );

  it("shows the dashboard to a person opening an invite link in their browser", () => {
    expect(visit("/i/invite-token-123")).toEqual({ kind: "site-file", file: "/index.html" });
  });

  it("sends an AI app using an invite link as its MCP address to the function", () => {
    expect(visit("/i/invite-token-123", AI_APP_HEADERS)).toEqual({ kind: "function" });
  });

  it.each(["/assets/index-abc123.js", "/sw.js", "/manifest.webmanifest"])("serves the built file %s as it is", (path) => {
    expect(visit(path)).toEqual({ kind: "site-file", file: path });
  });

  it("sends an API address even when its query string looks like a page", () => {
    expect(visit("/api/items?place=fridge")).toEqual({ kind: "function" });
  });
});
