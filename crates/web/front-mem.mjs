// How much memory the page holds as each way in is entered and left again.
//
//   node crates/web/front-mem.mjs http://127.0.0.1:8080/ [rounds]
//
// The front-menu smoke's path (story, hunt, versus, valley), each left to the
// main menu, with the browser's resident memory (every chrome process, from
// `ps`) and the page's JavaScript heap printed after each leave. A page whose
// memory climbs each time round has a leak; one that levels off does not.
import { execSync } from 'node:child_process';
import { menuOf, launch } from './menu-hand.mjs';
import { mayskip } from './drawing.mjs';

const [url, rounds = '1'] = process.argv.slice(2);
const { browser, step, errors, finish } = await launch(40);
const page = await browser.newPage({ viewport: { width: 1000, height: 700 } });
await mayskip(page);
const cdp = await page.context().newCDPSession(page);
await cdp.send('Performance.enable');
const hand = menuOf(page, 'page', errors, step);
const rss = () => {
  // Every chrome process by its kind (browser, renderer, gpu, ...), from the
  // `--type=` in its arguments.
  const out = execSync("ps -eo rss,args | grep -i '[c]hrome' || true").toString();
  let total = 0;
  const parts = {};
  for (const l of out.trim().split('\n')) {
    const m = l.trim().match(/^(\d+)\s+(.*)$/);
    if (!m) continue;
    const kb = Number(m[1]);
    const kind = (m[2].match(/--type=([a-z-]+)/) || [null, 'browser'])[1];
    total += kb;
    parts[kind] = (parts[kind] || 0) + kb;
  }
  return { total: Math.round(total / 1024), parts };
};
// SHOTS=1 takes the pictures the front smoke takes, at the same places.
const shots = process.env.SHOTS === '1';
let n = 0;
const shot = async () => {
  if (!shots) return;
  await hand.frames(3);
  await hand.shot(`target/front-mem-${n++ % 3}.png`);
};
// GC=1 collects the page's garbage first (CDP), so what is left is what the page
// holds rather than what it has not yet let go of.
const collect = process.env.GC === '1';
if (collect) await cdp.send('HeapProfiler.enable');
const report = async (label) => {
  if (collect) await cdp.send('HeapProfiler.collectGarbage');
  const m = Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map((x) => [x.name, x.value]));
  const r = rss();
  const split = Object.entries(r.parts).map(([k, v]) => `${k} ${Math.round(v / 1024)}`).join(', ');
  console.log(`${label}: resident ${r.total} MB (${split}); js heap ${Math.round(m.JSHeapUsedSize / 1048576)} MB of ${Math.round(m.JSHeapTotalSize / 1048576)}`);
};
await hand.open(url);
await hand.sees('Story');
await report('the main menu');
const leave = async (name) => {
  await hand.closed();
  await page.waitForTimeout(6_000);
  await shot();
  await report(`  in ${name}`);
  await hand.escape();
  await hand.sees('Main menu');
  await shot();
  await hand.press('Main menu');
  await hand.sees('Yes, to the main menu');
  await hand.press('Yes, to the main menu');
  await hand.sees('Story');
  await page.waitForTimeout(2_000);
  await report(`back from ${name}`);
};
for (let i = 0; i < Number(rounds); i++) {
  console.log(`-- round ${i + 1}`);
  await hand.press('Story');
  await leave('story');
  await hand.press('Hunt');
  await hand.sees('Hunt the Ridgeback');
  await hand.press('Hunt the Ridgeback');
  await leave('hunt');
  await hand.press('Versus');
  await hand.sees('Fight the computer');
  await hand.press('Fight the computer');
  await leave('versus');
  await hand.press('Explore');
  await hand.sees('The valley');
  await hand.press('The valley');
  await leave('valley');
}
await browser.close();
await finish('measured');
