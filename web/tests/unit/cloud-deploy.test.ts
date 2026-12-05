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
