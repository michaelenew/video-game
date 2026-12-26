// The page's drawing, skipped where nobody looks at it.
//
// Here everything is drawn in software: a picture takes the better part of a
// second, and the checks that press buttons, meet in a room or save a replay
// wait for pictures by the dozen. With `WEB_DRAW=0` those checks load a page
// whose draw calls do nothing. The game is the same game: it compiles its
// shaders, runs its frames and answers the mouse; only the pixels are left
// out. Two tabs through the menu's room: 17 minutes drawn, one without
// (2026-12-26).
//
// What such a run cannot see is a fault in the drawing itself, so it leaves no
// pictures. `scripts/web-smoke.sh --full` draws everything.
export const drawn = process.env.WEB_DRAW !== '0';

// Before the first page is opened: on a browser context, or on one page.
export const mayskip = async (target) => {
  if (drawn) return;
  await target.addInitScript(() => {
    for (const kind of [window.WebGL2RenderingContext, window.WebGLRenderingContext]) {
      if (!kind) continue;
      for (const call of ['drawElements', 'drawArrays', 'drawElementsInstanced', 'drawArraysInstanced', 'drawRangeElements']) {
        if (kind.prototype[call]) kind.prototype[call] = () => {};
      }
    }
  });
};

// A picture, if there is anything on it.
export const picture = async (page, options) => {
  if (drawn) await page.screenshot({ timeout: 120_000, ...options });
};
export const pictures = (names) => console.log(drawn ? `screenshots: ${names}` : 'no screenshots: this page was not drawn');
