import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

const WEB_FOLDER = resolve(__dirname, "../..");
const PUBLIC_FOLDER = resolve(WEB_FOLDER, "public");
const PNG_COLOUR_TYPE_WITHOUT_SEE_THROUGH = 2;

function publicFile(name: string) {
  return readFileSync(resolve(PUBLIC_FOLDER, name.replace(/^\//, "")));
}

function pictureFacts(name: string) {
  const picture = publicFile(name);
  return { width: picture.readUInt32BE(16), height: picture.readUInt32BE(20), colourType: picture[25] };
}

function homeScreenIcons(): Array<{ purpose: string }> {
  return JSON.parse(publicFile("manifest.webmanifest").toString()).icons;
}

describe("the Coordinate logo", () => {
  it("is the chat-to-done drawing: a person bubble and a robot bubble agreeing", () => {
    const logo = publicFile("logo.svg").toString();

    expect(logo).toContain("<title>Coordinate</title>");
    expect(logo).toContain('id="person-bubble"');
    expect(logo).toContain('id="robot-bubble"');
    expect(logo).toContain('id="agreed-tick"');
  });

  it("shows in the browser tab, with a picture fallback for older browsers", () => {
    const page = readFileSync(resolve(WEB_FOLDER, "index.html"), "utf8");

    expect(page).toContain('<link rel="icon" type="image/svg+xml" href="/logo.svg" />');
    expect(page).toContain('<link rel="icon" type="image/png" sizes="192x192" href="/icon-192.png" />');
  });

  it("is on the top of the README, pointing at a file that exists", () => {
    const readme = readFileSync(resolve(WEB_FOLDER, "../README.md"), "utf8");

    expect(readme).toContain('<img src="web/public/logo.svg" alt="Coordinate logo" width="96" />');
    expect(existsSync(resolve(WEB_FOLDER, "../web/public/logo.svg"))).toBe(true);
  });
});

describe("the home-screen icons", () => {
  it.each([
    ["icon-192.png", 192],
    ["icon-512.png", 512],
    ["icon-maskable-512.png", 512],
    ["apple-touch-icon.png", 180],
  ])("%s is %i pixels square", (name, size) => {
    const { width, height } = pictureFacts(name);

    expect({ width, height }).toEqual({ width: size, height: size });
  });

  it("gives Android a separate icon with room to crop into a circle, so the bubbles aren't cut off", () => {
    const icons = homeScreenIcons();

    expect(icons).toContainEqual({ src: "/icon-maskable-512.png", sizes: "512x512", type: "image/png", purpose: "maskable" });
    expect(icons.filter((icon) => icon.purpose.includes("maskable"))).toHaveLength(1);
  });

  it("has no see-through corners on the iPhone icon, which iOS would fill with black", () => {
    expect(pictureFacts("apple-touch-icon.png").colourType).toBe(PNG_COLOUR_TYPE_WITHOUT_SEE_THROUGH);
  });
});
