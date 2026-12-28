// A world entered on a slow machine, reproduced: the page with the CPU throttled (CDP) by RATE, every 20 s the renderer/browser memory by process kind and the game memory.
//   node crates/web/slow-entry.mjs URL RATE SECONDS [stay]   (WEB_DRAW=0 skips drawing)
// 2026-12-28: at RATE 4 the renderer and browser grow ~100 MB/s from the story entry until the page dies; at the menu they stay flat.
import { execSync } from 'node:child_process';
import { menuOf, launch, residentByKind } from './menu-hand.mjs';
import { mayskip } from './drawing.mjs';
const [url, rate, secs, extra] = process.argv.slice(2);
const { browser, step, errors } = await launch(30);
const ctx = extra === 'mute' ? await browser.newContext({ viewport: { width: 1000, height: 700 } }) : await browser.newContext({ viewport: { width: 1000, height: 700 } });
const page = await ctx.newPage();
let msgs = 0, bytes = 0; const kinds = {};
page.on('console', (m) => { msgs++; const t = m.text(); bytes += t.length; const k = t.slice(0, 18); kinds[k] = (kinds[k] || 0) + 1; });
await mayskip(page);
await page.addInitScript(() => {
  window.__gl = {};
  for (const kind of [window.WebGL2RenderingContext]) {
    for (const name of Object.getOwnPropertyNames(kind.prototype)) {
      const real = kind.prototype[name];
      if (typeof real !== 'function' || name === 'constructor') continue;
      kind.prototype[name] = function (...a) {
        const e = (window.__gl[name] ||= [0, 0]);
        e[0]++;
        for (const x of a) if (x && x.byteLength) e[1] += x.byteLength;
        return real.apply(this, a);
      };
    }
  }
});
if (extra === 'noaudio') await page.addInitScript(() => { window.AudioContext = undefined; window.webkitAudioContext = undefined; });
const hand = menuOf(page, 'page', errors, step);
await hand.open(url);
await hand.sees('Story');
const cdp = await ctx.newCDPSession(page);
await cdp.send('Emulation.setCPUThrottlingRate', { rate: Number(rate) });
if (extra !== 'stay') await hand.press('Story');
if (extra !== 'stay') await hand.closed();
for (let t = 0; t <= Number(secs); t += 20) {
  const p = await page.evaluate(() => ({ since: performance.now() - (window.__frames.at(-1)?.[0] ?? 0), n: window.__frames.filter((f) => performance.now() - f[0] < 20000).length, wasm: Math.round(window.__wasm.buffer.byteLength / 1048576) })).catch(() => null);
  console.log(`  console messages so far ${msgs}, ${Math.round(bytes/1024)} KB; top: ${Object.entries(kinds).sort((a,b)=>b[1]-a[1]).slice(0,3).map(([k,v])=>k.trim()+'='+v).join('; ')}`);
  const gl = await page.evaluate(() => Object.entries(window.__gl).sort((a, b) => b[1][0] - a[1][0]).slice(0, 7).map(([k, v]) => `${k} ${v[0]}x ${Math.round(v[1] / 1048576)}MB`).join('; ')).catch(() => 'no answer');
  console.log(`  gl: ${gl}`);
  console.log(`t=${t}s rate ${rate} ${p ? `frames20s ${p.n} last ${Math.round(p.since)}ms wasm ${p.wasm}MB` : 'page not answering'}: ${residentByKind()}`);
  await page.waitForTimeout(20000);
}
await browser.close();
