"""One whole stride, a landing to the same foot's next, averaged over people
and set against ours: python3 cycle.py <recordings> <ours.run> [slowest m/s]"""
import glob, sys, numpy as np
from measure import measure

WHAT = ["hip", "knee", "sole", "lift", "arm", "elbow", "armout"]
BODY = ["trunk", "head", "pelvis_turn", "shoulder_turn", "hipy"]


def cycles(path, least):
    m = measure(path); out = []
    if m is None: return out
    # Ours: only once the start is behind it.
    first = 1.1 if path.endswith(".run") else 0
    for s, o in (("Left", "Right"), ("Right", "Left")):
        for a, b in zip(m[s + "down"], m[s + "down"][1:]):
            b0, b1 = a[0], b[0]
            if b0 * m["dt"] < first: continue
            sp = m["speed"][b0:b1]
            if b1 - b0 < 40 or sp.mean() < least or sp.max() - sp.min() > 0.25 * sp.mean(): continue
            row = {}
            grid = np.linspace(b0, b1, 21)
            f = lambda x: np.interp(grid, np.arange(len(x)), x)
            for w in WHAT: row[w] = f(m[s + w])
            # Hands and feet of the other side half a stride round are the same thing.
            sg = 1 if s == "Left" else -1
            for w in BODY: row[w] = f(m[w]) * (sg if "turn" in w else 1)
            row["hipy"] = row["hipy"] / m["leg"]; row["lift"] = row["lift"] / m["leg"]
            row["_"] = (path.split("/")[-1], sp.mean(), (b1 - b0) * m["dt"], (a[1] - a[0]) / (b1 - b0))
            out.append(row)
    return out


if __name__ == "__main__":
    real = [c for p in glob.glob(sys.argv[1] + "/**/*.bvh", recursive=True) for c in cycles(p, float(sys.argv[3]) if len(sys.argv) > 3 else 3.6)]
    mine = cycles(sys.argv[2], 6.0)
    for c in real + mine: print("%-12s %.1f m/s  stride %.2f s  %.2f on the ground" % c["_"])
    print("\n%-14s" % "of the stride", " ".join("%5d" % p for p in range(0, 100, 10)))
    for w in WHAT + BODY:
        k = 100 if w in ("lift", "hipy") else 1
        for n, g in (("people", real), ("ours", mine)):
            if g: print("%-7s %-6s" % (w[:7] if n == "people" else "", n), " ".join("%5.0f" % (x * k) for x in np.mean([c[w] for c in g], 0)[:-1:2]))
