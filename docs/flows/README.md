# User flows

Every user flow is listed in `web/tests/e2e/flows/catalogue.ts`: its name and the title of each step. The same titles are used in three places:

- the design canvas, where each flow has its own page and each step is one full screen;
- the Playwright journeys, which walk each flow with `walkFlow(page, "<flow id>", [...steps])`, one `test.step` per screen;
- `tests/unit/flow-catalogue.test.ts`, which fails if a built flow has no journey.

A new flow starts on the canvas. Flows that are designed but not built yet have `isBuilt: false` and their screens in `docs/flows/designs/<flow id>-<step>.html`, using the app's own CSS classes. When one is built, set `isBuilt: true` and add its journey.

To refresh the canvas screens from the running app:

```sh
cd web
mkdir -p ../.check/flows
npm run flows:catalogue
npm run flows:capture
node ../scripts/design/flows-to-canvas.mjs --flows ../.check/flows/catalogue.json --captures ../.check/flows/screens --designs ../docs/flows/designs --out <canvas folder> --stylesheet <uploaded app stylesheet url>
```

Then publish the `project/Flow-*.dc.html` files and `project/canvas.json` to the canvas.
