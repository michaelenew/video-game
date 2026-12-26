#!/usr/bin/env python3
"""Write `MOUNDS` in crates/sim/src/underfall/bowl.rs from mound_parts.txt.

The pieces in the file are the shapes somebody chose. To them this adds the
small hollows (negative mounds) that take the floor's swells out from under
what stands on the grass and from under the run's animals, fitted by least
squares. See README.md. Needs numpy.

    ./scripts/cargo.sh build --release -p sim --example bowl_map
    python3 docs/world/bowl32/mounds.py
"""
import math, os, re, subprocess, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
TABLE = ROOT + '/crates/sim/src/underfall/bowl.rs'
PARTS = HERE + '/mound_parts.txt'

# Which pieces are the floor's, and so are taken out from under things.
FLOOR = ('bowl', 'swell')
# Which of `run::CAST` keep the ground they were scored on level (0 to 2 the
# run; 3 and 4, the quarrel, walk the swells as they are).
LEVEL_CAST = (0, 1, 2)


def read_parts():
    """(kind, segments) of every part, its move and its scales applied."""
    parts = []
    for line in open(PARTS):
        words = line.split('#')[0].split()
        if not words:
            continue
        if words[0] == 'part':
            name = words[1]
            dx, dz, tall, wide = map(float, words[2:6])
            parts.append((name.rsplit('-', 1)[0], []))
        else:
            x0, z0, x1, z1, r0, r1, h0, h1 = map(float, words)
            parts[-1][1].append((x0 + dx, z0 + dz, x1 + dx, z1 + dz,
                                 r0 * wide, r1 * wide, h0 * tall, h1 * tall))
    return parts


def ridge(x, z, r):
    """The height a long mound adds at the points (x, z), as `land.rs` does."""
    x0, z0, x1, z1, r0, r1, h0, h1 = r
    dx, dz = x1 - x0, z1 - z0
    length = math.hypot(dx, dz)
    t = (np.clip(((x - x0) * dx + (z - z0) * dz) / length, 0, length) / length
         if length > 0 else np.zeros(np.shape(x)))
    d = np.hypot(x - (x0 + dx * t), z - (z0 + dz * t))
    rad = r0 + (r1 - r0) * t
    u = np.clip((rad - d) / rad, 0, 1)
    return (h0 + (h1 - h0) * t) * u * u * (3 - 2 * u)


def level_places():
    """The rectangles whose ground is to stay where it was."""
    example = ROOT + '/target/release/examples/bowl_map'
    listing = subprocess.run([example], env=dict(os.environ, SCENE='1'),
                             capture_output=True, text=True, check=True).stdout
    boxes = set()
    for line in listing.splitlines():
        w = line.split()
        if w[0] == 'solid':
            x0, z0, x1, z1, y0, y1 = map(float, w[2:])
            if 185 <= y0 <= 190.5 and y1 > 190.02 and w[1] != 'mountain' and x0 > -350:
                boxes.add((x0 - 2, z0 - 2, x1 + 2, z1 + 2))
        elif int(w[1]) in LEVEL_CAST:
            x, z = float(w[2]), float(w[3])
            boxes.add((x - 5, z - 5, x + 5, z + 5))
    return sorted(set(tuple(round(v, 0) for v in b) for b in boxes))


def hollows(floor):
    """Small negative mounds that cancel `floor` over the level places."""
    step = 2.0
    xs, zs = np.arange(-420, 40, step), np.arange(-20, 700, step)
    gx, gz = np.meshgrid(xs, zs)
    px, pz = gx.ravel(), gz.ravel()
    height = sum(ridge(px, pz, r) for r in floor)
    d = np.full(len(px), 1e9)
    for a, b, c, e in level_places():
        d = np.minimum(d, np.hypot(np.maximum(np.maximum(a - px, px - c), 0),
                                   np.maximum(np.maximum(b - pz, pz - e), 0)))
    near = d < 75
    px, pz, height, d = px[near], pz[near], height[near], d[near]
    # What to take away: all of it on a place, easing to none a way off.
    t = np.clip(d / np.maximum(26, 8 * height), 0, 1)
    want = height * (1 - t * t * (3 - 2 * t))
    weight = np.where(d <= 0.01, 8.0, 1.0)
    px_w, pz_w = px[want > .15], pz[want > .15]
    seen, cand = set(), []
    for r, gap in ((9, 7), (16, 11), (26, 17), (40, 26)):
        for x, z in zip(px_w, pz_w):
            k = (int(x // gap), int(z // gap), r)
            if k not in seen:
                seen.add(k)
                c = ((k[0] + .5) * gap, (k[1] + .5) * gap)
                cand.append((c[0], c[1], c[0], c[1], r, r, 1.0, 1.0))
    a = np.zeros((len(px), len(cand)), np.float32)
    for j, c in enumerate(cand):
        a[:, j] = ridge(px, pz, c)
    aw = a * weight[:, None].astype(np.float32)
    ata, atc = aw.T @ aw, aw.T @ (want * weight).astype(np.float32)
    lip = np.linalg.norm(ata, 2)
    x = np.zeros(len(cand), np.float32)
    y, tk = x.copy(), 1.0
    for _ in range(4000):
        xn = np.maximum(y - (ata @ y - atc + 2.0) / lip, 0)
        tn = (1 + math.sqrt(1 + 4 * tk * tk)) / 2
        y = xn + np.float32((tk - 1) / tn) * (xn - x)
        x, tk = xn, tn
    left = (height - a @ x)[d <= 0.01]
    print('%d hollows; left on the level places %.2f to %.2f m'
          % ((x > .08).sum(), left.min(), left.max()))
    return [(*c[:6], -float(h), -float(h)) for c, h in zip(cand, x) if h > .08]


def main():
    parts = read_parts()
    mounds = [r for _, segs in parts for r in segs]
    mounds += hollows([r for kind, segs in parts if kind in FLOOR for r in segs])
    rows = ''.join('    (%s),\n' % ', '.join(str(int(round(v * 100))) for v in r)
                   for r in mounds)
    source = open(TABLE).read()
    new, n = re.subn(r'(pub const MOUNDS: \[\([^)]*\); )\d+(\] = \[\n).*?(\n\];)',
                     lambda m: '%s%d%s%s];' % (m[1], len(mounds), m[2], rows),
                     source, flags=re.S)
    assert n == 1, 'MOUNDS not found'
    open(TABLE, 'w').write(new)
    print('%d mounds written' % len(mounds))


if __name__ == '__main__':
    main()
