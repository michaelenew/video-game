// Tried 2026-12-26 for mend 1 of first-measure.md, not used by any script. Each page check was copied and
// one line added after its browser context or page was made: await blind(contextOrPage);
// A picture is drawn again once a check sets window.__blind = false.
// Skip the drawing itself while `window.__blind` is set.
export const blind = (target) => target.addInitScript(() => {
  window.__blind = true;
  for (const P of [window.WebGL2RenderingContext, window.WebGLRenderingContext]) {
    if (!P) continue;
    for (const f of ['drawElements', 'drawArrays', 'drawElementsInstanced', 'drawArraysInstanced', 'drawRangeElements']) {
      const real = P.prototype[f];
      if (real) P.prototype[f] = function (...a) { if (!window.__blind) return real.apply(this, a); };
    }
  }
});
