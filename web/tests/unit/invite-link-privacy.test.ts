import fs from "node:fs";
import path from "node:path";

const DASHBOARD_PAGE = path.resolve(import.meta.dirname, "../../index.html");

describe("keeping invite links private", () => {
  it("never tells other sites which page you came from, so an invite link can't leak that way", () => {
    expect(fs.readFileSync(DASHBOARD_PAGE, "utf8")).toContain('<meta name="referrer" content="no-referrer" />');
  });
});
