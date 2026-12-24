// A page asked for nothing opens on the front screen, and Play plays.
//
//   ./scripts/web-smoke.sh            # runs this after replay-smoke
//   node crates/web/front-smoke.mjs http://127.0.0.1:8080/ target/front-smoke
//
// The bare address, as somebody is sent it. The screen is pictured, Play is
// clicked, and the first line the dying hunter says is pictured after it, then
// Escape's own screen. What is drawn is in a canvas, so the pictures are the
// proof and a person looks at them; what this fails on is an error, or a page
// that shows the same picture after Play as before it.
import { createRequire } from 'node:module';
import { execSync } from 'node:child_process';

const root = execSync('npm root -g').toString().trim();
const { chromium } = createRequire(root + '/')('playwright');

const [url, prefix = 'target/front-smoke', size = '1000x700'] = process.argv.slice(2);
if (!url) {
  console.error('usage: node crates/web/front-smoke.mjs <url> [prefix] [WxH]');
  process.exit(2);
}
const [width, height] = size.split('x').map(Number);
// The whole of it has a limit: a page that stops drawing takes no key and
// answers nothing, and a press waits for it for ever (2026-12-24).
let step = 'starting the browser';
const LIMIT = 8;
setTimeout(() => {
  console.error(`gave up after ${LIMIT} minutes, while: ${step}`);
  process.exit(1);
}, LIMIT * 60_000).unref();
const browser = await chromium.launch({
  args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'],
});
const page = await browser.newPage({ viewport: { width, height } });
const errors = [];
const logs = [];
page.on('console', (m) => (m.type() === 'error' ? errors.push(`console: ${m.text()}`) : logs.push(m.text())));
page.on('pageerror', (e) => errors.push(`page: ${e.message}`));
step = 'loading the page';
await page.goto(url, { waitUntil: 'load', timeout: 120_000 });
const until = async (said, ms) => {
  const end = Date.now() + ms;
  while (Date.now() < end && !logs.some((l) => l.includes(said))) await page.waitForTimeout(1_000);
};
step = 'waiting for the first view';
await until('cover lifts', 180_000);
await page.locator('canvas').focus({ timeout: 180_000 });
await page.waitForTimeout(5_000);
const box = await page.locator('canvas').boundingBox();
const shot = (name) => page.screenshot({ path: `${prefix}-${name}.png`, clip: box, timeout: 120_000 });
step = 'the landing picture';
const landing = await shot('landing');
// Play is at 105,303 of a 760-high canvas and everything is set by the height
// (`front.rs`), but for the ends of the scale.
const k = Math.min(1.8, Math.max(0.45, box.height / 760));
step = 'Play';
await page.mouse.move(box.x + 90 * k, box.y + 303 * k);
await page.waitForTimeout(3_000);
await page.mouse.down();
await page.waitForTimeout(300);
await page.mouse.up();
await page.waitForTimeout(8_000);
const playing = await shot('play');
if (landing.equals(playing)) errors.push('Play changed nothing');
step = 'Escape, after Play';
await page.keyboard.press('Escape');
await page.waitForTimeout(4_000);
await shot('stopped');
await browser.close();
console.log(`screenshots: ${prefix}-landing.png ${prefix}-play.png ${prefix}-stopped.png`);
if (errors.length) {
  console.error(`${errors.length} problem(s):`);
  for (const e of errors.slice(0, 10)) console.error(`  ${e}`);
  process.exit(1);
}
