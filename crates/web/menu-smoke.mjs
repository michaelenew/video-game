// The Esc menu makes a room, and another tab joins it from the menu.
//
//   ./scripts/web-smoke.sh            # runs this after room-smoke
//   node crates/web/menu-smoke.mjs http://127.0.0.1:8080/ target/menu-smoke
//
// No link is typed into an address bar here. The first tab presses Escape and
// clicks Create a room; the link it shows is read back from the address bar
// (where the game also puts it) and pasted into the second tab's Join box,
// which the second tab reaches the same way. Both tabs must then be in one
// group (the room is the town's: `net::group`). The rooms are
// `?board=tabs`, for the same reason as room-smoke.mjs.
//
// The menu is drawn by egui into the canvas, so its buttons have no DOM: they
// are clicked by position. The positions are the menu's own layout (anchored
// at 18,150 in the canvas, `crates/game/src/menu.rs`, and never taller than
// the canvas below that, so egui does not push it up -- which it did for a
// while, 2026-10-22, and Create a room clicked the Versus stages); if that
// layout moves, so do these.
import { createRequire } from 'node:module';
import { execSync } from 'node:child_process';

const root = execSync('npm root -g').toString().trim();
const { chromium } = createRequire(root + '/')('playwright');

const [url, prefix = 'target/menu-smoke'] = process.argv.slice(2);
if (!url) {
  console.error('usage: node crates/web/menu-smoke.mjs <url> [screenshot-prefix]');
  process.exit(2);
}
// The whole of it has a limit: a page that stops drawing takes no key and
// answers nothing, and a press waits for it for ever (2026-12-24).
let step = 'starting the browser';
const LIMIT = 18;
setTimeout(() => {
  console.error(`gave up after ${LIMIT} minutes, while: ${step}`);
  process.exit(1);
}, LIMIT * 60_000).unref();
const browser = await chromium.launch({
  args: [
    '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist',
    '--disable-features=WebRtcHideLocalIpsWithMdns',
  ],
});
const context = await browser.newContext({ viewport: { width: 900, height: 700 } });
await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: new URL(url).origin });
const errors = [];
const page = async (name) => {
  const p = await context.newPage();
  p.on('console', (m) => m.type() === 'error' && errors.push(`${name} console: ${m.text()}`));
  p.on('pageerror', (e) => errors.push(`${name} page: ${e.message}`));
  // The game says when its first view is built and shown (`opening.rs`), and
  // hears nothing before it. How long that takes is this machine's business,
  // and with another tab already playing it is much longer: a flat 25 seconds
  // pressed Escape at a page still loading (2026-12-24).
  let shown = false;
  p.on('console', (m) => {
    if (m.text().startsWith('opening: cover lifts')) shown = true;
  });
  const began = Date.now();
  await p.goto(`${url}${url.includes('?') ? '&' : '?'}board=tabs`, { waitUntil: 'load', timeout: 120_000 });
  while (!shown && Date.now() - began < 300_000) await p.waitForTimeout(1_000);
  if (!shown) errors.push(`${name}: the game did not show its first view in five minutes`);
  await frames(p, 5);
  console.log(`${name} tab showing after ${Math.round((Date.now() - began) / 1000)} s`);
  return p;
};
// Wait for the page to have drawn `n` more pictures, however long it takes:
// the game reads the mouse and keys once a picture, and here a picture can be
// a tenth of a second or three.
const frames = (p, n) => p.evaluate((n) => new Promise((done) => {
  const next = () => (n-- > 0 ? requestAnimationFrame(next) : done());
  next();
}), n);
const status = (p) => p.evaluate(() => document.getElementById('online-status')?.textContent ?? '');
// Where the canvas is, so a position in the menu is a position on the page.
const at = async (p, x, y) => {
  const box = await p.locator('canvas').boundingBox();
  return [box.x + x, box.y + y];
};
// A click with the pointer settled first: egui has to have drawn a button
// under the pointer before the press. How long the press lasts is up to the
// machine: two pictures can be seconds apart here, and the game has to take it
// for a click all the same (`front.rs`, `dress`).
const click = async (p, [x, y]) => {
  await p.mouse.move(x, y);
  await frames(p, 4);
  await p.mouse.down();
  await p.mouse.up();
  await frames(p, 4);
};
// Where Everything else is on the stopped screen, at this window's size.
const ELSE = [100, 250];
const menu = async (p) => {
  await p.locator('canvas').focus({ timeout: 180_000 });
  await p.keyboard.press('Escape');
  await frames(p, 5);
  // Esc stops the game and shows its own few words (`front.rs`); the window
  // with the rooms in it is behind the fourth, Everything else.
  await p.screenshot({ path: `${prefix}-${p === second ? 'second' : 'first'}-stopped.png`, timeout: 120_000 });
  await click(p, await at(p, ELSE[0], ELSE[1]));
  await frames(p, 3);
};

let second;
step = 'the first tab';
const first = await page('first');
await menu(first);
await first.screenshot({ path: `${prefix}-menu.png`, timeout: 120_000 });
await click(first, await at(first, 70, 228));
await frames(first, 5);
const link = await first.evaluate(() => location.href);
await first.screenshot({ path: `${prefix}-room.png`, timeout: 120_000 });
console.log(`first tab made: ${link}`);
// Copy link: the button under the link, and then the clipboard holds it.
await click(first, await at(first, 54, 318));
const copied = await first.evaluate(() => navigator.clipboard.readText()).catch((e) => `(unreadable: ${e})`);
console.log(`clipboard after Copy link: ${copied}`);
if (copied !== link) errors.push(`Copy link put ${JSON.stringify(copied)} on the clipboard, not the link`);
if (!link.includes('room=') || !link.includes('#key=')) errors.push(`no room in the address bar after Create: ${link}`);

step = 'the second tab';
second = await page('second');
await menu(second);
await click(second, await at(second, 160, 304));
await second.keyboard.type(link, { delay: 5 });
await frames(second, 4);
await click(second, await at(second, 316, 304));
await second.screenshot({ path: `${prefix}-second-joining.png`, timeout: 120_000 });

step = 'the two meeting';
const deadline = Date.now() + 240_000;
let a = '', b = '';
while (Date.now() < deadline) {
  [a, b] = [await status(first), await status(second)];
  if (a.includes('in a group') && b.includes('in a group')) break;
  await first.waitForTimeout(1_000);
}
await second.screenshot({ path: `${prefix}-joined.png`, timeout: 120_000 });
await browser.close();
console.log(`first tab:  ${a}`);
console.log(`second tab: ${b}`);
console.log(`screenshots: ${prefix}-menu.png ${prefix}-room.png ${prefix}-joined.png`);
if (!a.includes('in a group')) errors.push(`the tab that made the room should be in a group; it says: ${a}`);
if (!b.includes('in a group')) errors.push(`the tab that joined should be in a group; it says: ${b}`);
if (errors.length) {
  console.error(`${errors.length} problem(s):`);
  for (const e of errors.slice(0, 10)) console.error(`  ${e}`);
  process.exit(1);
}
console.log('a room made in the menu was joined from the menu');
