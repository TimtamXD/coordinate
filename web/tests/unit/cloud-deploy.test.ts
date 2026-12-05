import fs from "node:fs";
import path from "node:path";

const README = fs.readFileSync(path.resolve(import.meta.dirname, "../../../README.md"), "utf8");

function deployLink(): URL {
  const link = README.match(/\(https:\/\/vercel\.com\/new\/clone\?[^)]+\)/)?.[0].slice(1, -1);
  if (!link) throw new Error("The README has no Deploy with Vercel link");
  return new URL(link);
}

describe("the one-tap Deploy with Vercel button", () => {
  it("creates a Turso database for you instead of asking you to make one", () => {
    const stores = JSON.parse(deployLink().searchParams.get("stores") ?? "[]");

    expect(stores).toEqual([expect.objectContaining({ type: "integration", integrationSlug: "tursocloud", productSlug: "database" })]);
  });

  it("asks you to type in no settings", () => {
    expect(deployLink().searchParams.get("env")).toBeNull();
  });

  it("deploys Coordinate's own repository", () => {
    expect(deployLink().searchParams.get("repository-url")).toBe("https://github.com/timmytamz/coordinate");
  });

  it("names your copy differently from Coordinate's own repository, so GitHub accepts it", () => {
    expect(deployLink().searchParams.get("repository-name")).toBe("coordinate-home");
  });
});

describe("the cloud copy's addresses", () => {
  const vercel = JSON.parse(fs.readFileSync(path.resolve(import.meta.dirname, "../../../vercel.json"), "utf8"));
  const serverAddresses = vercel.rewrites
    .filter((rewrite: { destination: string }) => rewrite.destination === "/api/coordinate")
    .map((rewrite: { source: string }) => rewrite.source);

  it.each(["/.well-known/:path*", "/oauth/register", "/oauth/token"])("sends %s to the server, so AI apps can sign in", (address) => {
    expect(serverAddresses).toContain(address);
  });

  it("sends AI apps using an invite link to the server, but leaves people opening it to the dashboard", () => {
    const inviteRewrites = vercel.rewrites.filter((rewrite: { source: string }) => rewrite.source === "/i/:token");

    expect(inviteRewrites).toEqual([
      { source: "/i/:token", has: [{ type: "header", key: "accept", value: "(.*)text/event-stream(.*)" }], destination: "/api/coordinate" },
      { source: "/i/:token", has: [{ type: "header", key: "content-type", value: "(.*)application/json(.*)" }], destination: "/api/coordinate" },
    ]);
  });

  it("leaves the Allow page to the dashboard", () => {
    expect(serverAddresses).not.toContain("/oauth/authorize");
  });
});
