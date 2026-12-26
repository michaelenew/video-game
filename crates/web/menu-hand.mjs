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
  setTimeout(() => {
    console.error(`gave up after ${minutes} minutes, while: ${at.step}`);
    for (const e of errors.slice(0, 10)) console.error(`  ${e}`);
    process.exit(1);
  }, minutes * 60_000).unref();
  const browser = await chromium.launch({
    args: [
      '--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist',
      '--disable-features=WebRtcHideLocalIpsWithMdns',
    ],
  });
  const finish = (well) => {
    if (errors.length) {
      console.error(`${errors.length} problem(s):`);
      for (const e of errors.slice(0, 10)) console.error(`  ${e}`);
      process.exit(1);
    }
    console.log(well);
  };
  return { browser, step: (s) => { at.step = s; }, errors, finish };
};

export const menuOf = (page, name, errors, step) => {
  let shown = false;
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
  const frames = (n) => page.evaluate((n) => new Promise((done) => {
    const next = () => (n-- > 0 ? requestAnimationFrame(next) : done());
    next();
  }), n);
  const until = async (what, test, seconds = 120) => {
    step(`${name}: ${what}`);
    const end = Date.now() + seconds * 1000;
    while (!test()) {
      if (Date.now() > end) {
        errors.push(`${name}: waited ${seconds} s for ${what}; the menu says: ${[...spots.keys()].join(', ') || 'nothing'}`);
        await page.screenshot({ path: 'target/menu-hand-lost.png', timeout: 60_000 }).catch(() => {});
        console.error(errors.join('\n'));
        process.exit(1);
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
      await hand.sees(words);
      const b = await box();
      const [x, y] = spots.get(words);
      await page.mouse.move(b.x + x, b.y + y);
      await frames(4);
      await page.mouse.down();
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
    shot: async (path) => { if (drawn) await picture(page, { path, clip: await box() }); },
  };
  return hand;
};
