// The menu makes a room, and another tab joins it from the menu.
//
//   ./scripts/web-smoke.sh            # runs this after room-smoke
//   node crates/web/menu-smoke.mjs http://127.0.0.1:8080/ target/menu-smoke
//
// No link is typed into an address bar here. The first tab presses Escape,
// Friends, Make a room; the link it shows is read back from the address bar
// (where the game also puts it) and pasted into the second tab's box, which
// the second tab reaches the same way. Both tabs must then be in one group
// (the room is the town's: `net::group`). The rooms are `?board=tabs`, for the
// same reason as room-smoke.mjs.
import { menuOf, launch } from './menu-hand.mjs';
import { mayskip } from './drawing.mjs';

const [url, prefix = 'target/menu-smoke'] = process.argv.slice(2);
if (!url) {
  console.error('usage: node crates/web/menu-smoke.mjs <url> [screenshot-prefix]');
  process.exit(2);
}
// Two tabs drawn in software side by side: seventeen and a half minutes with
// the page's sun (2026-12-26), so eighteen cut off a page that was well. The
// limit is for one that has stopped.
const { browser, step, errors, finish } = await launch(30);
const context = await browser.newContext({ viewport: { width: 900, height: 700 } });
await mayskip(context);
await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: new URL(url).origin });
const tab = async (name) => {
  const page = await context.newPage();
  const hand = menuOf(page, name, errors, step);
  await hand.open(`${url}${url.includes('?') ? '&' : '?'}board=tabs`);
  await hand.escape();
  await hand.press('Friends');
  await hand.sees('Join');
  return [page, hand];
};
const status = (p) => p.evaluate(() => document.getElementById('online-status')?.textContent ?? '');

const [first, one] = await tab('first');
await one.shot(`${prefix}-menu.png`);
await one.press('Make a room');
await one.sees('Copy the link');
const link = await first.evaluate(() => location.href);
await one.shot(`${prefix}-room.png`);
console.log(`first tab made: ${link}`);
await one.press('Copy the link');
const copied = await first.evaluate(() => navigator.clipboard.readText()).catch((e) => `(unreadable: ${e})`);
console.log(`clipboard after Copy the link: ${copied}`);
if (copied !== link) errors.push(`Copy the link put ${JSON.stringify(copied)} on the clipboard, not the link`);
if (!link.includes('room=') || !link.includes('#key=')) errors.push(`no room in the address bar after Make a room: ${link}`);

const [second, two] = await tab('second');
await two.press('link box');
await second.keyboard.type(link, { delay: 5 });
await two.frames(4);
await two.press('Join');
await two.shot(`${prefix}-second-joining.png`);

step('the two meeting');
const deadline = Date.now() + 240_000;
let a = '', b = '';
while (Date.now() < deadline) {
  [a, b] = [await status(first), await status(second)];
  if (a.includes('in a group') && b.includes('in a group')) break;
  await first.waitForTimeout(1_000);
}
await two.shot(`${prefix}-joined.png`);
// Out of a room of friends to the main menu, and a room for a fight chosen
// there, and out of that.
const out = async () => {
  await two.press('Back');
  await two.press('Main menu');
  await two.shot(`${prefix}-leaving.png`);
  await two.press('Yes, to the main menu');
  await two.sees('Story');
  const left = await second.evaluate(() => location.href);
  if (left.includes('room=')) errors.push(`still in a room at the main menu: ${left}`);
};
await out();
await two.press('Versus');
await two.press('With friends');
await two.sees('Copy the link');
await two.shot(`${prefix}-versus-room.png`);
await out();
await two.shot(`${prefix}-out.png`);
await browser.close();
console.log(`first tab:  ${a}`);
console.log(`second tab: ${b}`);
if (!a.includes('in a group')) errors.push(`the tab that made the room should be in a group; it says: ${a}`);
if (!b.includes('in a group')) errors.push(`the tab that joined should be in a group; it says: ${b}`);
await finish('a room made in the menu was joined from the menu');
