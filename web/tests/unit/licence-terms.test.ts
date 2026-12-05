import fs from "node:fs";
import path from "node:path";

function repoFile(name: string): string {
  return fs.readFileSync(path.resolve(import.meta.dirname, "../../..", name), "utf8");
}

function readmeLicenceSection(): string {
  return repoFile("README.md").split("## Licence")[1] ?? "";
}

describe("Coordinate's licence", () => {
  it("is PolyForm Noncommercial 1.0.0, so nobody may sell it without asking", () => {
    expect(repoFile("LICENSE")).toContain("# PolyForm Noncommercial License 1.0.0");
  });

  it("names Tim as the one who licenses it", () => {
    expect(repoFile("LICENSE")).toMatch(/Required Notice: Copyright 2026 Tim/);
  });
});

describe("the plain-English terms", () => {
  const terms = repoFile("TERMS.md");

  it("allow any household to copy and run its own Coordinate, including through the Deploy button", () => {
    expect(terms).toMatch(/Deploy with Vercel/);
    expect(terms).toMatch(/your own copy/i);
  });

  it("forbid selling it or running it as a paid service", () => {
    expect(terms).toMatch(/sell/i);
    expect(terms).toMatch(/paid service/i);
  });

  it("say that versions released before the change stay under MIT", () => {
    expect(terms).toMatch(/v0\.6\.0.*MIT|MIT.*v0\.6\.0/s);
  });
});

describe("the README", () => {
  it("names the new licence and points to the plain-English terms", () => {
    expect(readmeLicenceSection()).toContain("PolyForm Noncommercial 1.0.0");
    expect(readmeLicenceSection()).toContain("(TERMS.md)");
  });

  it("no longer calls Coordinate MIT licensed", () => {
    expect(readmeLicenceSection().trim()).not.toBe("MIT");
  });
});
