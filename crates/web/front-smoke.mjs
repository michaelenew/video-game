// A page asked for nothing opens on the main menu, and every way of playing
// comes back to it.
//
//   ./scripts/web-smoke.sh            # runs this after replay-smoke
//   node crates/web/front-smoke.mjs http://127.0.0.1:8080/ target/front-smoke
//
// The bare address, as somebody is sent it: story, a hunt, a fight with the
// computer, each left by Escape and Main menu, and a hunt again after. Each
// screen is pictured. What is drawn is in a canvas, so the buttons are found
// by where the game says they are (`menu:` lines, `front.rs`, `say`), and a
// button that never comes is the failure.
import { menuOf, launch, resident } from './menu-hand.mjs';
import { mayskip, pictures } from './drawing.mjs';

const [url, prefix = 'target/front-smoke', size = '1000x700'] = process.argv.slice(2);
if (!url) {
  console.error('usage: node crates/web/front-smoke.mjs <url> [prefix] [WxH]');
  process.exit(2);
}
const [width, height] = size.split('x').map(Number);
const { browser, step, errors, finish } = await launch(18);
const page = await browser.newPage({ viewport: { width, height } });
await mayskip(page);
const hand = menuOf(page, 'page', errors, step);
await hand.open(url);
// **Drawn less** (2026-12-28): a picture only at the main menu and at each way
// in's first frame (`shot`); `look` is for the rest, which the quick form never
// took and the full form takes only with FRONT_ALL=1. A stalled frame is what
// is under test, and a picture of every screen is for a person.
const shot = async (name) => { await hand.frames(3); await hand.shot(`${prefix}-${name}.png`); };
const look = async (name) => { if (process.env.FRONT_ALL === '1') await shot(name); };
await hand.sees('Story');
await shot('1-main');
// Collect transitions before pressing. A fast browser can start the tape
// before the hand has finished reporting the click.
const story = [];
let lifted = 0;
page.on('console', m => {
  const line = m.text();
  if (line.startsWith('story: ')) story.push(line);
  if (line.startsWith('opening: cover lifts')) lifted++;
  if (line.startsWith('Opening replay diverged') || line.includes('recording is incompatible')) errors.push(line);
});
const leave = async (n, name, opening = false) => {
  // Into the game: no menu, and it has drawn a while.
  await hand.closed();
  if (opening) {
    if (story.shift() !== 'story: recording started') errors.push(`${name}: missing recording`);
    // Space skips only once the cover is up no more (`main.rs`: `opening.held()`);
    // a slow load would swallow it. Wait for the cover, bounded, then skip.
    for (let t = 0; t < 120 && lifted === 0; t++) await page.waitForTimeout(500);
    await hand.frames(4);
    await look(`${n}-opening`);
    await page.keyboard.press('Space');
    await hand.frames(6);
    if (story.shift() !== 'story: recruit ready') errors.push(`${name}: skip did not open a solo Recruit`);
  }
  await page.waitForTimeout(6_000);
  await hand.settle(`${name}'s first frame`);
  await shot(`${n}-${name}`);
  await hand.escape();
  await hand.sees('Main menu');
  await look(`${n}-${name}-esc`);
  await hand.press('Main menu');
  await hand.sees('Yes, to the main menu');
  if (n === 2) await look(`${n}-${name}-sure`);
  await hand.press('Yes, to the main menu');
  await hand.sees('Story');
  await hand.collect();
  console.log(`  back at the main menu: the browser holds ${resident()} MB`);
};
await hand.press('Story');
await leave(2, 'story', true);
await look('2-main-again');
await hand.press('Hunt');
await hand.sees('Hunt the Ridgeback');
await look('3-hunt-pick');
await hand.press('Hunt the Ridgeback');
await leave(4, 'hunt');
await hand.press('Versus');
await hand.sees('Fight the computer');
await look('5-versus-pick');
await hand.press('Fight the computer');
await leave(6, 'versus');
await hand.press('Explore');
await hand.sees('The valley');
await look('7-explore');
await hand.press('The valley');
await leave(8, 'valley');
await look('9-main-last');
// Optional longer run. Type into the actual canvas, keep two independent
// recruits, reload from disk and select the first again.
if (process.env.FRONT_CHARACTERS === '1') {
  for (const [n, name, color, sign] of [[10, 'River', 'Jade', 'Peak'], [11, 'Sol', 'Rose', 'Star']]) {
    await hand.press('Characters');
    await hand.press('Name');
    await page.keyboard.type(name);
    await hand.frames(4);
    await hand.press(color);
    await hand.press(sign);
    await shot(`${n}-preview`);
    await hand.press('Keep and play');
    await leave(n, name, true);
  }
  await hand.open(url);
  await hand.press('Characters');
  await hand.sees('River');
  await hand.sees('Sol');
  await shot('12-reloaded');
  await hand.press('River');
  await leave(13, 'selected', true);
}
await browser.close();
pictures(`${prefix}-*.png`);
await finish('every way in came back to the main menu');
