// A hand for the game's menus: finds a choice by its words and presses it.
//
// The menus are drawn into the canvas, so there is nothing in the page to find
// a button by. The game says where each choice is every time that changes, on
// the console: `menu: Story@90,260 | Hunt@80,330` (`crates/game/src/front.rs`,
// `say`), and this presses there. Used by front-smoke.mjs and menu-smoke.mjs.
import { createRequire } from 'node:module';
import { execSync } from 'node:child_process';
import { drawn, picture } from './drawing.mjs';

const root = execSync('npm root -g').toString().trim();
const { chromium } = createRequire(root + '/')('playwright');

// A browser, and a limit on the whole run: a page that stops drawing answers
// nothing, and a press waits for it for ever (2026-12-24).
export const launch = async (minutes) => {
  const at = { step: 'starting the browser' };
  const errors = [];
  let browser;
  const stop = (code) => stopWith(browser, code);
  // A limit about the machine's speed is stretched on a busy one (WEB_PATIENCE, set by scripts/web-smoke.sh), and
  // let go of when the run has ended: it fired after the front menu's work was done (2027-01-02).
  const patience = Number(process.env.WEB_PATIENCE || 1);
  const limit = setTimeout(async () => {
    console.error(`gave up after ${minutes * patience} minutes, while: ${at.step}`);
    for (const e of errors.slice(0, 10)) console.error(`  ${e}`);
    await stop(1);
  }, minutes * patience * 60_000);
  limit.unref();
  browser = await chromium.launch({
    args: [
      '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist',
      '--disable-features=WebRtcHideLocalIpsWithMdns',
    ],
  });
  const finish = async (well) => {
    clearTimeout(limit);
    if (errors.length) {
      console.error(`${errors.length} problem(s):`);
      for (const e of errors.slice(0, 10)) console.error(`  ${e}`);
      await stop(1);
    }
    console.log(well);
  };
  return { browser, step: (s) => { at.step = s; }, errors, finish };
};

// Leave with the browser closed: a process that exits with it open leaves the
// browser alive beside the next one (2026-12-28). A browser too stuck to close
// is not waited for.
export const stopWith = async (browser, code) => {
  await Promise.race([
    browser?.close().catch(() => {}),
    new Promise((done) => setTimeout(done, 20_000)),
  ]);
  process.exit(code);
};

// The browser's resident memory, in MB, summed over its processes, for a
// step to say what it holds.
// The same, by kind of process (browser, renderer, gpu-process, ...), as text.
export const residentByKind = () => {
  const out = execSync("ps -eo rss,args | grep -i '[c]hrome' || true").toString();
  const parts = {};
  for (const l of out.trim().split('\n')) {
    const m = l.trim().match(/^(\d+)\s+(.*)$/);
    if (!m) continue;
    const kind = (m[2].match(/--type=([a-z-]+)/) || [null, 'browser'])[1];
    parts[kind] = (parts[kind] || 0) + Number(m[1]);
  }
  return Object.entries(parts).map(([k, v]) => `${k} ${Math.round(v / 1024)}`).join(', ');
};

export const resident = () => {
  const kb = execSync("ps -eo rss,args | grep '[c]hrome-headless-shell' | awk '{s+=$1} END {print s+0}'").toString();
  return Math.round(Number(kb) / 1024);
};

export const menuOf = (page, name, errors, step) => {
  let shown = false;
  // **A record of the page's own pace**: each animation frame's time, kept in
  // the page, so a step that stalls can say how long the frames were taking
  // (2026-12-28: a screenshot that never came back on one machine and did on
  // another).
  // **No pointer lock in a smoke** (2026-12-28): a headless browser answers a
  // locked pointer with a stream of mouse events (the trace of a stalled page
  // showed 85,000 `WidgetInputHandler` messages a second, 380 MB in eight
  // seconds), which a page that keeps up reads and a slow one does not: its
  // renderer and browser grew 100 MB/s each until the tab died. A person's
  // mouse does not do that. The menus are pressed by position and Escape is
  // sent as a key, which is what `escape` does when nothing is locked.
  // POINTER_LOCK=1 puts it back.
  if (process.env.POINTER_LOCK !== '1') {
    page.addInitScript(() => { Element.prototype.requestPointerLock = function () {}; });
  }
  page.addInitScript(() => {
    // The game's own linear memory, caught as the module is instantiated: a
    // wasm module can hold at most four gigabytes, and the page's process
    // dies at it.
    for (const call of ['instantiate', 'instantiateStreaming']) {
      const real = WebAssembly[call];
      WebAssembly[call] = async (...args) => {
        const made = await real.apply(WebAssembly, args);
        const instance = made.instance || made;
        if (instance.exports?.memory instanceof WebAssembly.Memory) window.__wasm = instance.exports.memory;
        return made;
      };
    }
    window.__frames = [];
    let last = performance.now();
    const tick = (now) => {
      window.__frames.push([now, now - last]);
      if (window.__frames.length > 4000) window.__frames.splice(0, 2000);
      last = now;
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });
  const pace = async (label) => {
    const p = await page.evaluate(() => {
      const now = performance.now();
      const recent = window.__frames.filter((f) => now - f[0] < 20_000);
      return { n: recent.length, longest: Math.max(0, ...recent.map((f) => f[1])), since: now - (window.__frames.at(-1)?.[0] ?? 0), wasm: window.__wasm ? Math.round(window.__wasm.buffer.byteLength / 1048576) : -1 };
    }).catch(() => null);
    console.log(`  ${label}: ${p ? `${p.n} frames in the last 20 s, the longest ${Math.round(p.longest)} ms, the last ${Math.round(p.since)} ms ago, the game's memory ${p.wasm} MB` : 'the page does not answer'}; the browser holds ${resident()} MB`);
  };
  let spots = new Map();
  page.on('console', (m) => {
    const said = m.text();
    if (m.type() === 'error') errors.push(`${name} console: ${said}`);
    if (said.startsWith('opening: cover lifts')) shown = true;
    if (said.startsWith('menu:')) {
      spots = new Map(said.slice(5).split(' | ').filter((s) => s.includes('@')).map((s) => {
        const i = s.lastIndexOf('@');
        return [s.slice(0, i).trim(), s.slice(i + 1).split(',').map(Number)];
      }));
    }
  });
  page.on('pageerror', (e) => errors.push(`${name} page: ${e.message}`));
  // Wait for the page to have drawn `n` more pictures, however long it takes:
  // the game reads the mouse and keys once a picture, and here a picture can
  // be a tenth of a second or three.
  // **Bounded**: a page that has stopped drawing (killed for memory, or
  // starved) never answers, and waiting on it is the 18 minutes a stalled run
  // took before it gave up (2026-12-28).
  const frames = (n) => Promise.race([
    page.evaluate((n) => new Promise((done) => {
      const next = () => (n-- > 0 ? requestAnimationFrame(next) : done());
      next();
    }), n),
    new Promise((_, no) => setTimeout(() => no(new Error(`${name}: the page drew no ${n} pictures in 3 minutes`)), 180_000)),
  ]).catch(async (e) => {
    errors.push(e.message);
    console.error(errors.join('\n'));
    await stopWith(page.context().browser(), 1);
  });
  const until = async (what, test, seconds = 120) => {
    step(`${name}: ${what}`);
    const end = Date.now() + seconds * 1000;
    while (!test()) {
      if (Date.now() > end) {
        errors.push(`${name}: waited ${seconds} s for ${what}; the menu says: ${[...spots.keys()].join(', ') || 'nothing'}`);
        await page.screenshot({ path: 'target/menu-hand-lost.png', timeout: 60_000 }).catch(() => {});
        console.error(errors.join('\n'));
        await stopWith(page.context().browser(), 1);
      }
      await page.waitForTimeout(250);
    }
  };
  // Longer than playwright's own half minute: drawn in software, a page that is
  // well has taken that to answer (2026-12-26).
  const box = () => page.locator('canvas').boundingBox({ timeout: 180_000 });
  const hand = {
    frames,
    open: async (url) => {
      // A second visit verifies persistence. The last menu and cover
      // belonged to the previous page, even at the very same URL.
      shown = false;
      spots.clear();
      const began = Date.now();
      await page.goto(url, { waitUntil: 'load', timeout: 120_000 });
      await until('the first view', () => shown, 300);
      await page.locator('canvas').focus({ timeout: 180_000 });
      await frames(5);
      console.log(`${name} showing after ${Math.round((Date.now() - began) / 1000)} s`);
    },
    sees: (words) => until(`"${words}"`, () => spots.has(words)),
    closed: () => until('the menu to close', () => spots.size === 0),
    // The pointer settles first: egui has to have drawn a button under it.
    press: async (words) => {
      // A newly measured row can shift between the menu announcement
      // and the actual click. Follow it before committing a single press.
      await hand.sees(words);
      for (let attempt = 0; ; attempt++) {
        const b = await box();
        const [x, y] = spots.get(words) ?? [];
        if (x === undefined || attempt > 3) throw new Error(`${name}: lost "${words}" before click`);
        await page.mouse.move(b.x + x, b.y + y);
        await frames(2); // 4 before 2027-01-02: a drawn frame is a second here, and the position is checked after them
        const now = spots.get(words);
        if (now && now[0] === x && now[1] === y) break;
      }
      await page.mouse.down();
      await frames(1);
      await page.mouse.up();
      await frames(4);
    },
    escape: async () => {
      // A captured mouse is let go by the browser itself on Escape, which a
      // scripted key does not do: let it go as the browser would.
      const held = await page.evaluate(() => {
        const held = !!document.pointerLockElement;
        if (held) document.exitPointerLock();
        return held;
      });
      if (!held) await page.keyboard.press('Escape');
      await frames(5);
    },
    pace,
    // **Wait for the page to land a frame** before a picture is asked for: the
    // first frame of a world is built in one go, and a screenshot asked of a page
    // that is inside it waits behind it and takes the page's process with it
    // (2026-12-28, one machine). Says what each kind of process holds while it
    // waits, so the next stall names the process.
    settle: async (label, seconds = 300) => {
      const end = Date.now() + seconds * 1000;
      let next = 0;
      for (;;) {
        const since = await page.evaluate(() => performance.now() - (window.__frames.at(-1)?.[0] ?? 0)).catch(() => 1e9);
        if (since < 3000) break;
        if (Date.now() > end) { errors.push(`${name}: no frame for ${seconds} s at ${label}`); break; }
        if (Date.now() > next) { console.log(`  waiting at ${label}: the last frame ${Math.round(since / 1000)} s ago; ${residentByKind()}`); next = Date.now() + 30_000; }
        await page.waitForTimeout(500);
      }
      console.log(`  at ${label}: ${residentByKind()}`);
    },
    // **Let go of the page's garbage** (2026-12-28): a world's files arrive as
    // buffers the page copies into the game and drops, and Chrome collects them
    // late when memory is plentiful -- the renderer measured 1.4-1.8 GB in a
    // world and 1.1-1.4 GB with the garbage collected; on a slow machine, with
    // frames of ten seconds, it climbed to 3 GB and the page died at 5.5 GB.
    // Collected after every way out, a smoke holds what the game holds.
    collect: async () => {
      const cdp = await page.context().newCDPSession(page);
      await cdp.send('HeapProfiler.enable').catch(() => {});
      await cdp.send('HeapProfiler.collectGarbage').catch(() => {});
      await cdp.detach().catch(() => {});
    },
    shot: async (path) => {
      if (!drawn) return;
      await pace(`before ${path}`);
      await picture(page, { path, clip: await box() });
    },
  };
  return hand;
};
