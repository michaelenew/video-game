#!/usr/bin/env python3
"""Draw the ecology run's pictures from its data (crates/sim/src/bin/ecology.rs
writes docs/world/creatures/generator/ecology/{underfall,wood}.json).

    python3 scripts/ecology-sheet.py [datadir]

For each place, two PNGs beside the data (Pillow only):
  <place>-web.png  the food web: a node a kind (sized by its settled count,
                   rings by diet), an arrow from eater to eaten, grey where a
                   kind has died out, a dashed ring on a mutant.
  <place>-map.png  a top-down map: the candidate ground, each living kind's
                   den (square) and feeding ground (circle), joined by a line.
"""
import json, math, os, sys
from PIL import Image, ImageDraw, ImageFont

D = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
    os.path.dirname(__file__), "..", "docs", "world", "creatures", "generator", "ecology")
COL = {"graze": (86, 160, 70), "browse": (150, 170, 60), "hunt": (200, 60, 50),
       "scavenge": (150, 100, 60), "filter": (60, 130, 200)}
FONT = ImageFont.load_default()
try:
    FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 11)
    BIG = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 16)
except Exception:
    BIG = FONT


def arrow(d, a, b, r, col):
    dx, dy = b[0] - a[0], b[1] - a[1]
    n = math.hypot(dx, dy) or 1
    ux, uy = dx / n, dy / n
    s = (a[0] + ux * r[0], a[1] + uy * r[0])
    e = (b[0] - ux * r[1], b[1] - uy * r[1])
    d.line([s, e], fill=col, width=1)
    for sgn in (1, -1):
        ang = math.atan2(-uy, -ux) + sgn * 0.45
        d.line([e, (e[0] + 8 * math.cos(ang), e[1] + 8 * math.sin(ang))], fill=col, width=1)


def radius(n):
    return 7 + 3.2 * math.log10(max(n, 1) + 1) ** 1.3 if n else 6


def web(data, path):
    W, H = 1500, 1000
    im = Image.new("RGB", (W, H), (250, 248, 242))
    d = ImageDraw.Draw(im)
    nodes = data["nodes"]
    d.text((20, 14), data["place"] + ": who eats whom (arrow: eater to eaten)", fill=(20, 20, 20), font=BIG)
    # Rows by trophic level: base foods under, then those that eat only base, then hunters.
    eats = {n["id"]: [] for n in nodes}
    for e in data["edges"]:
        eats[e["from"]].append(e["to"])
    level = {}
    for n in nodes:
        level[n["id"]] = 0 if n["feeding"] != "hunt" else None
    for _ in range(6):
        for n in nodes:
            if n["feeding"] == "hunt":
                ls = [level[j] for j in eats[n["id"]] if level.get(j) is not None]
                level[n["id"]] = (max(ls) + 1) if ls else 1
    rows = {}
    for n in nodes:
        rows.setdefault(min(level[n["id"]] if level[n["id"]] is not None else 1, 3), []).append(n)
    pos = {}
    keys = sorted(rows)
    for r, k in enumerate(keys):
        y = H - 130 - r * (H - 260) / max(len(keys) - 1, 1)
        lst = sorted(rows[k], key=lambda n: (n["feeding"], n["name"]))
        for i, n in enumerate(lst):
            x = 70 + (i + 0.5) * (W - 140) / len(lst)
            pos[n["id"]] = (x, y + (14 if i % 2 else -14))
    for e in data["edges"]:
        a, b = nodes[e["from"]], nodes[e["to"]]
        # Only what is eaten at the end of the run, and easily: the rest is the
        # web before the die-offs, which is the table's job.
        if not (a["lives"] and b["lives"]) or e["ease"] < 300:
            continue
        col = (150, 60, 50)
        arrow(d, pos[e["from"]], pos[e["to"]], (radius(a["count"]), radius(b["count"])), col)
    for n in nodes:
        x, y = pos[n["id"]]
        r = radius(n["count"])
        c = COL[n["feeding"]] if n["lives"] else (200, 200, 200)
        d.ellipse([x - r, y - r, x + r, y + r], fill=c, outline=(40, 40, 40))
        if n["mutant"]:
            d.ellipse([x - r - 4, y - r - 4, x + r + 4, y + r + 4], outline=(120, 40, 160), width=2)
        label = n["name"] + ("" if n["lives"] else " x") + ("\n%d" % n["count"] if n["lives"] else "")
        d.text((x - 14, y + r + 2), label, fill=(30, 30, 30), font=FONT)
    lx = 20
    for k, c in COL.items():
        d.ellipse([lx, H - 40, lx + 14, H - 26], fill=c)
        d.text((lx + 18, H - 40), k, fill=(30, 30, 30), font=FONT)
        lx += 110
    d.text((lx, H - 40), "grey x = died out; purple ring = mutant; size = settled count (log); number = count",
           fill=(30, 30, 30), font=FONT)
    im.save(path)


def mapview(data, path):
    S, M = 1100, 60
    spots = data["spots"]
    xs = [s[0] for s in spots] + [n["den"][0] for n in data["nodes"]] + [n["feed"][0] for n in data["nodes"]]
    zs = [s[1] for s in spots] + [n["den"][1] for n in data["nodes"]] + [n["feed"][1] for n in data["nodes"]]
    x0, x1, z0, z1 = min(xs) - 12, max(xs) + 12, min(zs) - 12, max(zs) + 12
    k = (S - 2 * M) / max(x1 - x0, z1 - z0)
    W, H = int(M * 2 + (x1 - x0) * k), int(M * 2 + (z1 - z0) * k)
    im = Image.new("RGB", (W, H), (250, 248, 242))
    d = ImageDraw.Draw(im)
    P = lambda x, z: (M + (x - x0) * k, M + (z - z0) * k)
    d.text((20, 14), data["place"] + ": dens (squares) and feeding grounds (circles), by kind", fill=(20, 20, 20), font=BIG)
    for s in data["spots"]:
        px, pz = P(s[0], s[1])
        d.rectangle([px - 2, pz - 2, px + 2, pz + 2], fill=(150, 190, 225) if s[2] else (222, 218, 205))
    for g in data["giants"]:
        px, pz = P(g[0], g[1])
        r = g[2] * k
        d.ellipse([px - r, pz - r, px + r, pz + r], fill=(60, 90, 50))
    for n in data["nodes"]:
        if not n["lives"]:
            continue
        c = COL[n["feeding"]]
        a, b = P(*n["den"]), P(*n["feed"])
        r = n["radius"] * k
        d.line([a, b], fill=c, width=1)
        d.ellipse([b[0] - r, b[1] - r, b[0] + r, b[1] + r], outline=c, width=2)
        h = 5 if not n["mutant"] else 3
        d.rectangle([a[0] - h, a[1] - h, a[0] + h, a[1] + h], fill=c, outline=(20, 20, 20))
        d.text((a[0] + 7, a[1] - 6), n["name"], fill=(20, 20, 20), font=FONT)
    lx = 20
    for kk, c in COL.items():
        d.rectangle([lx, H - 30, lx + 10, H - 20], fill=c)
        d.text((lx + 14, H - 32), kk, fill=(30, 30, 30), font=FONT)
        lx += 90
    d.text((lx, H - 32), "blue = water; green discs = trunks; small square = a mutant (not in the game's table)",
           fill=(30, 30, 30), font=FONT)
    im.save(path)


for name in ("underfall", "wood"):
    data = json.load(open(os.path.join(D, name + ".json")))
    web(data, os.path.join(D, name + "-web.png"))
    mapview(data, os.path.join(D, name + "-map.png"))
    print("drew", name)
