import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { crc32, deflateSync } from "node:zlib";
import { chromium } from "../../web/node_modules/playwright/index.mjs";

const PUBLIC_FOLDER = resolve(import.meta.dirname, "../../web/public");
const LOGO = readFileSync(resolve(PUBLIC_FOLDER, "logo.svg"), "utf8");
const LOGO_BACKGROUND = "#f9b5a2";
const FULL_BLEED = 1.12;
const MASKABLE_SAFE_ZONE = 0.8;

const ICONS = [
  { file: "icon-192.png", size: 192, scale: FULL_BLEED },
  { file: "icon-512.png", size: 512, scale: FULL_BLEED },
  { file: "apple-touch-icon.png", size: 180, scale: FULL_BLEED },
  { file: "icon-maskable-512.png", size: 512, scale: MASKABLE_SAFE_ZONE },
];

function pngChunk(kind, data) {
  const kindAndData = Buffer.concat([Buffer.from(kind, "ascii"), data]);
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const checksum = Buffer.alloc(4);
  checksum.writeUInt32BE(crc32(kindAndData));
  return Buffer.concat([length, kindAndData, checksum]);
}

function solidPng(size, redGreenBlueAlpha) {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size, 0);
  header.writeUInt32BE(size, 4);
  header.set([8, 2, 0, 0, 0], 8);
  const rows = Buffer.alloc(size * (1 + size * 3));
  for (let row = 0; row < size; row += 1) {
    for (let column = 0; column < size; column += 1) {
      const from = (row * size + column) * 4;
      redGreenBlueAlpha.copy(rows, row * (1 + size * 3) + 1 + column * 3, from, from + 3);
    }
  }
  const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  return Buffer.concat([signature, pngChunk("IHDR", header), pngChunk("IDAT", deflateSync(rows)), pngChunk("IEND", Buffer.alloc(0))]);
}

async function drawIcon(page, { size, scale }) {
  const logoAddress = `data:image/svg+xml;base64,${Buffer.from(LOGO).toString("base64")}`;
  const pixels = await page.evaluate(
    async ({ logoAddress, size, scale, background }) => {
      const logo = new Image();
      logo.src = logoAddress;
      await logo.decode();
      const canvas = document.createElement("canvas");
      canvas.width = canvas.height = size;
      const drawing = canvas.getContext("2d");
      drawing.fillStyle = background;
      drawing.fillRect(0, 0, size, size);
      const drawnSize = size * scale;
      drawing.drawImage(logo, (size - drawnSize) / 2, (size - drawnSize) / 2, drawnSize, drawnSize);
      return Array.from(drawing.getImageData(0, 0, size, size).data);
    },
    { logoAddress, size, scale, background: LOGO_BACKGROUND },
  );
  return solidPng(size, Buffer.from(pixels));
}

const browser = await chromium.launch({ executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH ?? "/opt/pw-browsers/chromium" });
const page = await browser.newPage();
for (const icon of ICONS) {
  writeFileSync(resolve(PUBLIC_FOLDER, icon.file), await drawIcon(page, icon));
}
await browser.close();
