// How long a course takes to open from the menu, and that it opens at all.
//
//   node crates/web/course-smoke.mjs http://127.0.0.1:8080/ target/course-smoke
//
// Presses Courses, then the first course, as a tester does, and prints the
// seconds from that press to a picture that moves again, and the longest the
// page stood frozen on the way. Drawn in software, so far slower than a
// person's machine: compare it with itself, not with a stopwatch.
import { menuOf, launch } from './menu-hand.mjs';

const [url, prefix = 'target/course-smoke'] = process.argv.slice(2);
if (!url) {
  console.error('usage: node crates/web/course-smoke.mjs <url> [screenshot-prefix]');
  process.exit(2);
}
const { browser, step, errors, finish } = await launch(15);
const page = await browser.newPage({ viewport: { width: 1280, height: 720 } });
const lifts = [];
page.on('console', (m) => {
  if (m.text().startsWith('opening: cover lifts')) lifts.push([Date.now(), m.text()]);
});
const hand = menuOf(page, 'courses', errors, step);
await hand.open(url);
await hand.press('Courses');
await hand.sees('The sword').catch(() => {});
await hand.shot(`${prefix}-page.png`);
await page.evaluate(() => {
  window.__gaps = { last: performance.now(), longest: 0, list: [] };
  const tick = () => {
    const now = performance.now(), g = now - window.__gaps.last;
    window.__gaps.last = now;
    if (g > window.__gaps.longest) window.__gaps.longest = g;
    if (g > 1000) window.__gaps.list.push(Math.round(g));
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
});
const before = lifts.length;
const began = Date.now();
await hand.press('The sword');
await hand.closed();
step('the course showing');
const end = Date.now() + 300_000;
while (lifts.length === before && Date.now() < end) await page.waitForTimeout(100);
if (lifts.length === before) errors.push('the course did not show in five minutes');
else console.log(`course opened ${((lifts[before][0] - began) / 1000).toFixed(1)} s after the press; ${lifts[before][1]}`);
await hand.frames(10);
const gaps = await page.evaluate(() => window.__gaps);
console.log(`longest frozen picture ${(gaps.longest / 1000).toFixed(1)} s; over a second: ${gaps.list.join(', ') || 'none'} ms`);
await page.keyboard.down('w');
await page.waitForTimeout(3000);
await page.keyboard.up('w');
await hand.shot(`${prefix}-running.png`);
await browser.close();
await finish('course-smoke: ok');
