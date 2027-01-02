// Load the published browser build in headless Chromium and say what it did.
//
//   ./scripts/web-smoke.sh            # builds if needed, serves, runs this
//   node crates/web/smoke.mjs http://127.0.0.1:8080/ target/web-smoke.png
//
// It is the browser-side half of `build-game.sh`'s validation: that script
// proves a browser *can compile* the module, and this proves the page then
// starts -- the module loads, the canvas gets a frame, the controls panel came
// out of the manual -- with no console error and no failed request. It exits
// non-zero on any of those, and prints the first few so the report can name
// them. The screenshot it leaves is the same evidence a person would give.
//
// Playwright comes from the global npm root (`./scripts/setup-tools.sh
// browser` puts it there) and finds its own Chromium; a machine that pins one
// elsewhere sets PLAYWRIGHT_BROWSERS_PATH, as the cloud containers do.
import { createRequire } from 'node:module';
import { execSync } from 'node:child_process';

const root = execSync('npm root -g').toString().trim();
const { chromium } = createRequire(root + '/')('playwright');

const [url, shot] = process.argv.slice(2);
if (!url) {
  console.error('usage: node crates/web/smoke.mjs <url> [screenshot.png]');
  process.exit(2);
}

const browser = await chromium.launch({
  // A software GPU: the page has to draw somewhere, and a headless runner
  // has no hardware.
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
const page = await browser.newPage({ viewport: { width: 1280, height: 760 } });
const errors = [];
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(`console: ${m.text()}`);
});
page.on('pageerror', (e) => errors.push(`page: ${e.message}`));
page.on('requestfailed', (r) => errors.push(`request: ${r.url()} ${r.failure()?.errorText}`));

// Every sound output the page opens, so it can be asked below whether it runs.
await page.addInitScript(() => {
  window.__sounds = [];
  window.AudioContext = class extends window.AudioContext {
    constructor(...options) {
      super(...options);
      window.__sounds.push(this);
    }
  };
});

// The game says on the console when its first view is built and shown
// (`opening.rs`): that is the page started, and what the check waits for.
let shown = false;
page.on('console', (m) => {
  if (m.text().startsWith('opening: cover lifts')) shown = true;
});

// `?dev` is `--dev`: the Oven and the overlay open, which exercises more of
// the page than the plain load does.
// A URL that already asks for something (`?hunt=gnawers`) gets `&dev`.
await page.goto(url + (url.includes('?') ? '&dev' : '?dev'), { waitUntil: 'load', timeout: 120_000 });
// The module is fifty megabytes and compiles on load, and here everything is
// drawn in software: on a slow day the first picture comes after fifty seconds,
// and a check that waited twenty-five called a good page broken (2026-12-24).
// So wait for the game to say it is showing, up to four minutes, and say how
// long that was.
const began = Date.now();
// A panic is the end of it: nothing more is coming, so say so at once.
const dead = () => errors.some((e) => e.includes('panicked'));
while (!shown && !dead() && Date.now() - began < 240_000) await page.waitForTimeout(1_000);
if (!shown) errors.push('the game did not show its first view in four minutes');
await page.waitForTimeout(8_000);
console.log(`showing after ${Math.round((Date.now() - began) / 1000)} s`);

const canvas = await page.evaluate(() => {
  const c = document.querySelector('canvas');
  return c ? { width: c.width, height: c.height } : null;
});
const text = await page.evaluate(() => document.body.innerText);
// The controls panel is generated from the manual, so a binding the game has
// and the page does not describe is a build that did not run the manual.
// The player's help is the three-click kit (manual's `complete` test names
// the same entries); the side buttons and F and R left it on 2026-12-31.
const expected = ['J or left click', 'K or right click', 'U or middle click', 'Fissure', 'Updraft'];
const missing = expected.filter((k) => !text.includes(k));
if (!canvas) errors.push('no canvas on the page');
if (missing.length) errors.push(`controls panel is missing: ${missing.join(', ')}`);

const picture = await page.screenshot({ ...(shot ? { path: shot } : {}), timeout: 120_000 });
// **Is the town in the sun?** A page can load without a word of complaint and
// be drawn all in shade: from the first page until 2026-12-26 a browser kept
// the sky's fill and dropped the sun (`game::onelight`), and every check
// passed. The road ahead of the first view, as grey from 0 to 1: 0.44 on the
// desktop, 0.16 without the sun. Only the plain page opens on the town.
if (!new URL(url).search) {
  const light = await page.evaluate(async (png) => {
    const bytes = Uint8Array.from(atob(png), (c) => c.charCodeAt(0));
    const road = await createImageBitmap(new Blob([bytes], { type: 'image/png' }), 480, 220, 600, 250);
    const g = new OffscreenCanvas(600, 250).getContext('2d');
    g.drawImage(road, 0, 0);
    const p = g.getImageData(0, 0, 600, 250).data;
    let sum = 0;
    for (let i = 0; i < p.length; i += 4) sum += 0.2126 * p[i] + 0.7152 * p[i + 1] + 0.0722 * p[i + 2];
    return sum / (p.length / 4) / 255;
  }, picture.toString('base64'));
  console.log(`the town's light: ${light.toFixed(3)} (0.44 on the desktop)`);
  if (light < 0.3) errors.push(`the town is dark: ${light.toFixed(3)}, under 0.3 (no sun?)`);
}
// A browser keeps a page silent until somebody clicks. The page has to start
// its sound on that click: it did not until 2026-12-23, and nothing said so.
await page.mouse.click(500, 300);
const sound = () => page.evaluate(() => window.__sounds.map((s) => s.state).join(', ') || 'none opened');
let heard = await sound();
for (let i = 0; i < 30 && heard !== 'running'; i++) {
  await page.waitForTimeout(1_000);
  heard = await sound();
}
if (heard !== 'running') errors.push(`the page is silent after a click: sound is ${heard}`);
await browser.close();

console.log(`sound after a click: ${heard}`);
console.log(`canvas: ${canvas ? `${canvas.width}x${canvas.height}` : 'none'}`);
console.log(`controls panel: ${expected.length - missing.length} of ${expected.length} expected entries`);
if (shot) console.log(`screenshot: ${shot}`);
if (errors.length) {
  console.error(`${errors.length} problem(s):`);
  for (const e of errors.slice(0, 10)) console.error(`  ${e}`);
  process.exit(1);
}
console.log('the page starts clean');
