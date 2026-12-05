import fs from "node:fs";
import path from "node:path";

const VERCEL_SETTINGS = path.resolve(import.meta.dirname, "../../../vercel.json");

describe("the phone app on a cloud copy", () => {
  it("serves the phone app files as files rather than the dashboard page", () => {
    const settings = JSON.parse(fs.readFileSync(VERCEL_SETTINGS, "utf8")) as { headers?: { source: string }[] };

    expect(settings.headers?.map((rule) => rule.source)).toEqual(expect.arrayContaining(["/sw.js"]));
  });
});
