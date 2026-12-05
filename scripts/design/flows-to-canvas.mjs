import fs from "node:fs";
import path from "node:path";

const SCREEN_WIDTH = 1280;
const SCREEN_MIN_HEIGHT = 820;
const GAP_BETWEEN_SCREENS = 80;
const TITLE_ABOVE_ROW = 300;
const FONTS = "https://fonts.googleapis.com/css2?family=Instrument+Serif&amp;family=DM+Sans:wght@400;600&amp;family=DM+Mono&amp;display=swap";
const NOT_YET_BUILT_STYLES = [
  ".setup-form { grid-template-columns: 1fr; }",
  ".dialog-backdrop { position: absolute; inset: 0; background: rgba(29, 29, 29, .32); display: flex; align-items: center; justify-content: center; }",
  ".dialog { max-width: 460px; background: var(--page); }",
  ".switcher { margin: 0 0 8px; }",
  ".join-code { font-size: 28px; letter-spacing: .12em; text-align: center; }",
].join("\n");

function option(name) {
  const index = process.argv.indexOf(`--${name}`);
  if (index === -1) throw new Error(`Missing --${name}`);
  return process.argv[index + 1];
}

function boardFileName(flowId, stepNumber) {
  return `Flow-${flowId}-${stepNumber}.dc.html`;
}

function withoutScripts(html) {
  return html.replace(/<script[\s\S]*?<\/script>/g, "").replace(/\{\{/g, "{ {");
}

function boardSource(screen, stylesheetUrl) {
  const height = Math.max(SCREEN_MIN_HEIGHT, screen.height);
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>${screen.title}</title>
<script src="./support.js"></script>
<link rel="stylesheet" href="${stylesheetUrl}">
</head>
<body>
<x-dc>
<helmet>
<link rel="stylesheet" href="${FONTS}">
<style>
body{margin:0}
a{color:#1d1d1d}a:hover{color:#6b6862}
${NOT_YET_BUILT_STYLES}
</style>
</helmet>
<div style="position: relative; width: ${SCREEN_WIDTH}px; min-height: ${height}px; background: #ffffff; overflow: hidden">
${withoutScripts(screen.html)}
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":${SCREEN_WIDTH},"height":${height}}}'>
class Component extends DCLogic {
renderVals() {
return {};
}
}
</script>
</body>
</html>
`;
}

function capturedScreens(folder) {
  return fs.readdirSync(folder).filter((file) => file.endsWith(".json")).map((file) => JSON.parse(fs.readFileSync(path.join(folder, file), "utf8")));
}

function designedScreens(folder, flows) {
  return fs.readdirSync(folder).filter((file) => file.endsWith(".html")).map((file) => {
    const [, flowId, stepNumber] = file.match(/^(.*)-(\d+)\.html$/);
    const flow = flows.find((candidate) => candidate.id === flowId);
    const number = Number(stepNumber);
    return { flowId, stepNumber: number, title: `${flow.name} ${number} · ${flow.steps[number - 1]}`, height: SCREEN_MIN_HEIGHT, html: fs.readFileSync(path.join(folder, file), "utf8") };
  });
}

function placeOnCanvas(canvas, flows, screens) {
  const flowPages = flows.map((flow) => ({ id: flow.id, name: flow.isBuilt ? flow.name : `${flow.name} (designed, not built yet)` }));
  canvas.pages = [{ id: "overview", name: "Overview" }, ...flowPages];
  for (const screen of screens) {
    const file = boardFileName(screen.flowId, screen.stepNumber);
    canvas.boards[file] = { x: (screen.stepNumber - 1) * (SCREEN_WIDTH + GAP_BETWEEN_SCREENS), y: 0, w: SCREEN_WIDTH, h: Math.max(SCREEN_MIN_HEIGHT, screen.height), title: screen.title, page: screen.flowId };
    if (!canvas.order.includes(file)) canvas.order.push(file);
  }
  for (const flow of flows) {
    const rowWidth = flow.steps.length * (SCREEN_WIDTH + GAP_BETWEEN_SCREENS) - GAP_BETWEEN_SCREENS;
    canvas.notes[`title-${flow.id}`] = { x: 0, y: -TITLE_ABOVE_ROW, text: flow.isBuilt ? flow.name : `${flow.name}: designed, not built yet`, kind: "title1", maxW: rowWidth, page: flow.id };
  }
  return canvas;
}

const flows = JSON.parse(fs.readFileSync(option("flows"), "utf8"));
const outputFolder = option("out");
const stylesheetUrl = option("stylesheet");
const screens = [...capturedScreens(option("captures")), ...designedScreens(option("designs"), flows)];
fs.mkdirSync(path.join(outputFolder, "project"), { recursive: true });
for (const screen of screens) fs.writeFileSync(path.join(outputFolder, "project", boardFileName(screen.flowId, screen.stepNumber)), boardSource(screen, stylesheetUrl));
const canvasPath = path.join(outputFolder, "project", "canvas.json");
fs.writeFileSync(canvasPath, JSON.stringify(placeOnCanvas(JSON.parse(fs.readFileSync(canvasPath, "utf8")), flows, screens)));
console.log(`${screens.length} screens on ${flows.length} flow pages`);
