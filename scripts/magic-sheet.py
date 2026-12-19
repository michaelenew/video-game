"""Draw the creature-magic sheet: each school's looks on three real bodies.

    cargo build --release -p sim --bin breedcheck
    mkdir -p target/contact
    ./target/release/breedcheck bred underfall > target/contact/bred_underfall.txt
    python3 -I scripts/magic-sheet.py target/contact docs/world/creatures/magic

Writes `<outdir>/sheet.png` (docs/world/creatures/magic/design.md section 10): one row a school
(stone, fire, air, light, dark, blood, shadow, shape), its name and colour down the left, then
the look the choosing rule (design section 3, each school's "chosen by" order) picks on three
bodies taken from the baked Underfall table -- a four-legged walker, a long-necked browser, a
many-legged trunk -- and a fourth column of three of the school's other looks on whichever body
has the part. The bodies are grey side-view boxes, as `scripts/bred-silhouettes.py` draws them
(its parse and its read of the dump are reused); the indicators are schematic shapes in the
school's colour. Where the first choice needs a part the body lacks, the rule falls to the next
and the cell says so. The first choice is always drawn: the seeded chance of the second
(section 3, step 3) is not.

What it cannot show: the game's drawing (there is none), the front view, motion (a halo that
brightens, a vent that opens), or the ground mark every attack also has. The colours are a
starting set; the palette is the Look lead's to settle."""
import importlib.util
import math
import os
import re
import sys

sys.dont_write_bytecode = True

from PIL import Image, ImageChops, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
_args = sys.argv[1:]
spec = importlib.util.spec_from_file_location("bsil", os.path.join(HERE, "bred-silhouettes.py"))
bsil = importlib.util.module_from_spec(spec)
sys.argv = sys.argv[:1]
spec.loader.exec_module(bsil)
bs = bsil.bs

PAPER = (250, 249, 245)
BODY = (172, 174, 182)
BODY_HEAD = (146, 148, 158)
BODY_EDGE = (92, 94, 104)
SS = 2  # supersample

# The three bodies, by their number in the Underfall table (breedcheck bred underfall).
BODIES = [
    (6, "four-legged walker"),
    (13, "long-necked browser"),
    (2, "many-legged trunk"),
]


def pick_bodies(cells):
    by = {c["idx"]: c for c in cells}
    return [(by[i], role) for i, role in BODIES]


# ---------------------------------------------------------------- the body


def hull_poly(gen):
    out = []
    for (tag, name, *_), cs in zip(gen["boxes"], gen["corners"]):
        pts = [(round(x, 4), round(y, 4)) for (x, y, _z) in cs]
        poly = bs.hull(pts)
        if len(poly) >= 3:
            out.append({"tag": tag, "name": name, "pts": poly})
    return out


def top_at(pts, x):
    ys = []
    for i in range(len(pts)):
        (x1, y1), (x2, y2) = pts[i], pts[(i + 1) % len(pts)]
        if x1 != x2 and (x1 <= x <= x2 or x2 <= x <= x1):
            ys.append(y1 + (x - x1) / (x2 - x1) * (y2 - y1))
    return min(ys) if ys else None


def bbox(polys):
    xs = [p[0] for q in polys for p in q["pts"]]
    ys = [p[1] for q in polys for p in q["pts"]]
    return min(xs), min(ys), max(xs), max(ys)


class Body:
    """A creature's side boxes in pixel space, with the anchors the looks attach to."""

    def __init__(self, c, w, h, bottom=0, top=0):
        self.c = c
        gen = c["gen"]
        desc = gen["desc"].split("|")
        org = desc[2].split() if len(desc) > 2 else []
        org += [""] * (5 - len(org))
        words = c["desc"]
        raw = hull_poly(gen)
        self.W, self.H = w, h
        xs = [p[0] for q in raw for p in q["pts"]]
        ys = [p[1] for q in raw for p in q["pts"]]
        lo_x, hi_x, lo_y, hi_y = min(xs), max(xs), min(ys), max(ys)
        bw, bh = max(hi_x - lo_x, 0.05), max(hi_y - lo_y, 0.05)
        room_x = w * 0.88
        room_y = (h - bottom - top) * 0.70  # headroom for what stands above the body
        s = min(room_x / bw, room_y / bh)
        self.s = s
        ox = (w - bw * s) / 2 - lo_x * s
        base = h - bottom - 4
        self.base = base
        self.polys = []
        for q in raw:
            pts = [(ox + x * s, base - (y - lo_y) * s) for x, y in q["pts"]]
            self.polys.append({"tag": q["tag"], "name": q["name"], "pts": pts})
        leg = lambda q: q["tag"] in ("limb", "foot") or re.match(r"^t\d+\.[lr]$", q["name"])
        self.legs = [q for q in self.polys if leg(q)]
        self.torso = [
            q for q in self.polys
            if q["tag"] == "torso" and not leg(q) and q["name"] not in ("sail", "lamp", "frill")
            and not q["name"].startswith("gland")
        ]
        self.head = [q for q in self.polys if q["tag"] == "head" and q["name"] in ("head", "jaw")]
        self.horns = [q for q in self.polys if q["name"] == "horns"]
        self.tail = [q for q in self.polys if q["tag"] == "tail"]
        self.sail = [q for q in self.polys if q["name"] in ("sail", "frill")]
        tx0, _, tx1, _ = bbox(self.torso)
        fore = [q for q in self.legs if q["name"].startswith("fore")]
        if not fore:
            fore = [q for q in self.legs if sum(p[0] for p in q["pts"]) / len(q["pts"]) > tx1 - 0.22 * (tx1 - tx0)]
        self.fore = fore
        self.k = 1.7 * max(self.torso_h() * 1.2, (tx1 - tx0) * 0.13, h * 0.12)
        # features (design section 2: what each look needs)
        crown = org[1]
        hide = org[3]
        self.f = {
            "tail": bool(self.tail),
            "clubtail": "club tail" in words,
            "dig": "digs" in words or "burrow" in words,
            "strike": any(q["name"].startswith("fore") for q in self.legs) and not re.match(r"^t\d", self.legs[0]["name"]),
            "back": True,
            "plates": hide in ("Plates", "Shell", "Armour") or "armoured" in words,
            "crown": crown not in ("Plain", "None", ""),
            "feelers": crown == "Feelers",
            "longneck": "long neck" in words,
            "forward": "long neck" not in words,
            "wings": "flies" in words or any(q["name"].startswith("wing") for q in self.polys),
            "frill": any(q["name"] == "frill" for q in self.polys) or "frill" in words,
            "fins": "finned" in words or "swims" in words,
            "legs": bool(self.legs),
            "bladetail": "blade" in words,
            "flank": True,
            "head": bool(self.head),
        }

    def torso_h(self):
        _, y0, _, y1 = bbox(self.torso)
        return y1 - y0

    # anchors, all in pixel space (y down)
    def hb(self):
        return bbox(self.head)

    def tbb(self):
        return bbox(self.torso)

    def back(self, n=7, a=0.1, b=0.9):
        x0, _, x1, _ = self.tbb()
        pts = []
        for i in range(n):
            x = x0 + (a + (b - a) * i / max(n - 1, 1)) * (x1 - x0)
            ys = [top_at(q["pts"], x) for q in self.torso]
            ys = [y for y in ys if y is not None]
            if ys:
                pts.append((x, min(ys)))
        return pts

    def tail_tip(self):
        if not self.tail:
            return None
        pts = [p for q in self.tail for p in q["pts"]]
        tip = min(pts, key=lambda p: p[0])
        cx = sum(p[0] for p in pts) / len(pts)
        cy = sum(p[1] for p in pts) / len(pts)
        d = (tip[0] - cx, tip[1] - cy)
        n = math.hypot(*d) or 1
        thick = max(bbox([q])[3] - bbox([q])[1] for q in self.tail)
        return tip, (d[0] / n, d[1] / n), (cx, cy), thick

    def lowest(self, q):
        return max(q["pts"], key=lambda p: p[1])


# ---------------------------------------------------------------- drawing kit


class Layer:
    def __init__(self, w, h):
        self.img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.img)

    def poly(self, pts, fill=None, line=None, w=2):
        self.d.polygon(pts, fill=fill, outline=None)
        if line is not None:
            self.d.line(list(pts) + [pts[0]], fill=line, width=w, joint="curve")

    def line(self, pts, col, w=2):
        self.d.line(pts, fill=col, width=w, joint="curve")

    def ell(self, cx, cy, rx, ry, fill=None, line=None, w=2):
        self.d.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=fill, outline=line, width=w)

    def glow(self, cx, cy, r, col, a=150):
        g = Image.new("RGBA", self.img.size, (0, 0, 0, 0))
        ImageDraw.Draw(g).ellipse([cx - r, cy - r, cx + r, cy + r], fill=col + (a,))
        g = g.filter(ImageFilter.GaussianBlur(r * 0.55))
        self.img = Image.alpha_composite(self.img, g)
        self.d = ImageDraw.Draw(self.img)

    def dashed(self, pts, col, w=2, on=9, off=6):
        for (x1, y1), (x2, y2) in zip(pts, pts[1:]):
            n = math.hypot(x2 - x1, y2 - y1)
            if n == 0:
                continue
            t = 0.0
            while t < n:
                e = min(t + on, n)
                self.d.line([x1 + (x2 - x1) * t / n, y1 + (y2 - y1) * t / n,
                             x1 + (x2 - x1) * e / n, y1 + (y2 - y1) * e / n], fill=col, width=w)
                t += on + off


def grow(pts, f, fy=None, about=None):
    fy = f if fy is None else fy
    cx = sum(p[0] for p in pts) / len(pts) if about is None else about[0]
    cy = sum(p[1] for p in pts) / len(pts) if about is None else about[1]
    return [(cx + (x - cx) * f, cy + (y - cy) * fy) for x, y in pts]


def shift(pts, dx, dy):
    return [(x + dx, y + dy) for x, y in pts]


def mid(pts):
    return sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts)


def wave(x0, y0, x1, y1, amp, n=14, ph=0.0):
    out = []
    dx, dy = x1 - x0, y1 - y0
    L = math.hypot(dx, dy) or 1
    nx, ny = -dy / L, dx / L
    for i in range(n + 1):
        t = i / n
        a = math.sin(t * math.pi * 2 + ph) * amp
        out.append((x0 + dx * t + nx * a, y0 + dy * t + ny * a))
    return out


def sub(c, a):
    return c + (a,)


# colours
STONE = (140, 142, 152)
EMBER = (255, 125, 40)
FIRE = (244, 112, 24)
FIRE_HOT = (255, 205, 80)
AIR = (178, 222, 252)
AIR_DEEP = (96, 156, 214)
LIGHT = (255, 178, 38)
LIGHT_CORE = (255, 238, 160)
DARK = (88, 36, 150)
BLOOD = (192, 14, 44)
BLOOD_DEEP = (104, 4, 24)
SHADOW = (22, 22, 32)
GOLD = (236, 184, 38)
GOLD_HI = (255, 228, 120)
EDGE = (50, 52, 60)


# ---------------------------------------------------------------- the looks
# each: f(B, L) draws onto layer L; B is the Body in pixel space.


def stone_tail_club(B, L):
    tip, d, c, th = B.tail_tip()
    r = max(B.k * 0.22, th * 1.4)
    cx, cy = tip[0] + d[0] * r * 0.5, tip[1] + d[1] * r * 0.5
    pts = [(cx + math.cos(a) * r * (1.0 if i % 2 else 0.8), cy + math.sin(a) * r * (1.0 if i % 2 else 0.8))
           for i, a in enumerate([j * math.pi / 4 + 0.3 for j in range(8)])]
    L.poly(pts, STONE, EDGE, 3)
    L.line([pts[1], pts[4], pts[6]], EMBER, 3)
    L.line([pts[2], (cx, cy), pts[7]], EMBER, 3)


def stone_spades(B, L):
    for q in B.fore:
        x, y = B.lowest(q)
        k = B.k
        pts = [(x - 0.11 * k, y - 0.28 * k), (x + 0.11 * k, y - 0.28 * k), (x + 0.26 * k, y + 0.02 * k), (x - 0.26 * k, y + 0.02 * k)]
        L.poly(pts, STONE, EDGE, 3)
        L.line([(x - 0.14 * k, y - 0.1 * k), (x, y - 0.2 * k), (x + 0.14 * k, y - 0.06 * k)], EMBER, 3)


def stone_crusted(B, L):
    for q in B.fore:
        pts = grow(q["pts"], 1.5, 1.12)
        cx, cy = mid(pts)
        L.poly(pts, STONE, EDGE, 3)
        _, y0, _, y1 = bbox([{"pts": pts}])
        z = [(cx + (7 if i % 2 else -7), y0 + (y1 - y0) * i / 5) for i in range(6)]
        L.line(z, EMBER, 3)


def stone_ridge(B, L):
    pts = B.back(7, 0.05, 0.95)
    k = B.k
    for (x1, y1), (x2, y2) in zip(pts, pts[1:]):
        mx = (x1 + x2) / 2
        L.poly([(x1, y1 + 2), (mx, min(y1, y2) - 0.3 * k), (x2, y2 + 2)], STONE, EDGE, 3)
    L.line([(x, y + 3) for x, y in pts], EMBER, 4)


def stone_plates(B, L):
    pts = B.back(5, 0.55, 0.9)
    k = B.k
    for x, y in pts:
        L.poly([(x - 0.17 * k, y + 0.02 * k), (x, y - 0.26 * k), (x + 0.17 * k, y + 0.02 * k), (x, y + 0.2 * k)], STONE, EDGE, 3)
        L.line([(x - 0.08 * k, y), (x + 0.08 * k, y - 0.02 * k)], EMBER, 3)


def fire_throat(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    cx, cy = x0 + (x1 - x0) * 0.42, y1 + 0.04 * k
    r = max(0.2 * k, (x1 - x0) * 0.26)
    L.glow(cx, cy, r * 1.3, FIRE, 150)
    L.ell(cx, cy, r, r * 1.15, FIRE, (150, 50, 5), 2)
    L.ell(cx, cy, r * 0.5, r * 0.55, FIRE_HOT)
    L.poly([(cx - r * 0.5, cy - r * 0.9), (cx, cy - r * 1.9), (cx + r * 0.5, cy - r * 0.9)], FIRE_HOT)


def flame(L, x, y, h, w, dx=0):
    L.poly([(x - w, y), (x - w * 0.5, y - h * 0.5), (x + dx, y - h), (x + w * 0.5, y - h * 0.45), (x + w, y)], FIRE, None)
    L.poly([(x - w * 0.5, y), (x + dx * 0.5, y - h * 0.62), (x + w * 0.5, y)], FIRE_HOT, None)


def fire_tail(B, L):
    tip, d, c, th = B.tail_tip()
    k = B.k
    L.glow(tip[0], tip[1] - 0.2 * k, 0.4 * k, FIRE, 150)
    for i, (dx, h) in enumerate([(-0.15, 0.42), (0.0, 0.58), (0.15, 0.4)]):
        flame(L, tip[0] + (i - 1) * 0.14 * k, tip[1], h * k, 0.09 * k, dx * k)
    for i in range(5):
        L.ell(tip[0] - 0.1 * k + i * 0.1 * k, tip[1] - (0.7 + 0.1 * (i % 3)) * k, 3, 3, FIRE_HOT)


def fire_horns(B, L):
    hs = B.horns or B.head
    x0, y0, x1, y1 = bbox(hs)
    k = B.k
    for i in range(3):
        x = x0 + (x1 - x0) * (0.2 + 0.3 * i)
        L.line(wave(x, y0 - 0.05 * k, x + 0.04 * k, y0 - 0.55 * k, 0.05 * k, 12, i), sub(FIRE, 230), 4)
    L.glow((x0 + x1) / 2, y0, 0.25 * k, FIRE, 120)


def fire_flanks(B, L):
    x0, y0, x1, y1 = B.tbb()
    n = 6
    k = B.k
    for i in range(n):
        x = x0 + (x1 - x0) * (0.12 + 0.76 * i / (n - 1))
        y = y0 + (y1 - y0) * 0.5
        L.glow(x, y, 0.14 * k, FIRE, 160)
        L.poly([(x - 0.03 * k, y - 0.14 * k), (x + 0.04 * k, y - 0.14 * k), (x + 0.01 * k, y + 0.14 * k), (x - 0.06 * k, y + 0.14 * k)], FIRE_HOT, (170, 60, 5), 1)


def fire_gills(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    for i in range(3):
        x = x0 + (x1 - x0) * (0.06 + 0.1 * i)
        L.glow(x, (y0 + y1) / 2, 0.1 * k, FIRE, 150)
        L.line([(x, y0 + (y1 - y0) * 0.25), (x - 0.06 * k, y0 + (y1 - y0) * 0.8)], FIRE_HOT, 4)


def fan(L, ox, oy, ang0, ang1, r, n, fill, line, ribs=True, w=2):
    pts = [(ox, oy)]
    for i in range(n + 1):
        a = ang0 + (ang1 - ang0) * i / n
        pts.append((ox + math.cos(a) * r, oy - math.sin(a) * r))
    L.poly(pts, fill, line, w)
    if ribs:
        for i in range(1, n):
            a = ang0 + (ang1 - ang0) * i / n
            L.line([(ox, oy), (ox + math.cos(a) * r, oy - math.sin(a) * r)], line, 1)


def air_wings(B, L):
    x0, y0, x1, y1 = B.tbb()
    k = B.k
    ox, oy = x0 + (x1 - x0) * 0.68, y0 + 0.1 * k
    fan(L, ox, oy, math.radians(15), math.radians(120), 0.95 * k, 6, sub(AIR, 150), AIR_DEEP, True, 2)
    fan(L, ox - 0.05 * k, oy, math.radians(130), math.radians(160), 0.7 * k, 2, sub(AIR, 120), AIR_DEEP, True, 2)


def air_vane(B, L):
    tip, d, c, th = B.tail_tip()
    k = B.k
    x0, y0 = c
    for i in range(1, 6):
        t = i / 5
        x, y = x0 + (tip[0] - x0) * t, y0 + (tip[1] - y0) * t
        l = (0.12 + 0.2 * t) * k
        L.poly([(x, y), (x - 0.14 * k, y - l), (x - 0.04 * k, y - l * 0.2)], sub(AIR, 190), AIR_DEEP, 1)
        L.poly([(x, y), (x - 0.14 * k, y + l), (x - 0.04 * k, y + l * 0.2)], sub(AIR, 190), AIR_DEEP, 1)
    fan(L, tip[0], tip[1], math.radians(150), math.radians(220), 0.35 * k, 4, sub(AIR, 170), AIR_DEEP, True, 1)


def air_frill(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    ox, oy = x0 + (x1 - x0) * 0.15, y0 + (y1 - y0) * 0.3
    fan(L, ox, oy, math.radians(70), math.radians(175), 0.75 * k, 7, sub(AIR, 170), AIR_DEEP, True, 2)


def air_bellows(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    cx, cy = x0 + (x1 - x0) * 0.4, y1 + 0.12 * k
    r = max(0.24 * k, (x1 - x0) * 0.3)
    L.ell(cx, cy, r, r * 0.9, sub(AIR, 150), AIR_DEEP, 3)
    L.ell(cx, cy, r * 0.6, r * 0.5, None, AIR_DEEP, 2)
    for i in range(3):
        L.line(wave(cx - r * 1.5, cy + r * 0.2 * (i - 1), cx - r * 0.2, cy + r * 0.1 * (i - 1), 0.05 * k, 8), sub(AIR_DEEP, 200), 2)


def light_halo(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    cx, cy = (x0 + x1) / 2, y0 - 0.34 * k
    r = 0.26 * k
    L.glow(cx, cy, r * 1.8, LIGHT, 150)
    L.ell(cx, cy, r, r * 0.4, None, LIGHT, 5)
    L.ell(cx, cy, r, r * 0.4, None, LIGHT_CORE, 2)
    for i in range(10):
        a = i * math.pi / 5
        L.line([(cx + math.cos(a) * r * 1.2, cy + math.sin(a) * r * 0.55), (cx + math.cos(a) * r * 1.6, cy + math.sin(a) * r * 0.85)], LIGHT, 3)


def light_lure(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    sx, sy = x0 + (x1 - x0) * 0.6, y0 + 2
    ex, ey = x1 + 0.34 * k, y0 - 0.44 * k
    pts = [(sx + (ex - sx) * t, sy + (ey - sy) * t - math.sin(t * math.pi) * 0.3 * k) for t in [i / 10 for i in range(11)]]
    L.line(pts, EDGE, 3)
    L.glow(ex, ey, 0.32 * k, LIGHT, 170)
    L.ell(ex, ey, 0.1 * k, 0.1 * k, LIGHT, (170, 100, 0), 2)
    L.ell(ex, ey, 0.05 * k, 0.05 * k, LIGHT_CORE)


def light_facets(B, L):
    pts = B.back(5, 0.15, 0.85)
    k = B.k
    for x, y in pts:
        d = [(x - 0.14 * k, y + 0.12 * k), (x, y - 0.14 * k), (x + 0.14 * k, y + 0.12 * k), (x, y + 0.3 * k)]
        L.poly(d, LIGHT, (160, 100, 0), 2)
        L.line([d[0], d[2]], LIGHT_CORE, 2)
        L.line([d[1], d[3]], LIGHT_CORE, 2)


def light_lanterns(B, L):
    x0, y0, x1, y1 = B.tbb()
    k = B.k
    for i in range(5):
        x = x0 + (x1 - x0) * (0.12 + 0.76 * i / 4)
        y = y0 + (y1 - y0) * 0.58
        L.glow(x, y, 0.16 * k, LIGHT, 190)
        L.ell(x, y, 0.07 * k, 0.07 * k, LIGHT_CORE, (190, 120, 0), 2)


def light_crest(B, L):
    hs = B.horns or B.head
    x0, y0, x1, y1 = bbox(hs)
    k = B.k
    for i in range(4):
        x = x0 + (x1 - x0) * (0.15 + 0.22 * i)
        h = (0.38 - 0.06 * abs(i - 1.5)) * k
        L.poly([(x - 0.06 * k, y0 + 2), (x + 0.03 * k * (i - 1.5), y0 - h), (x + 0.06 * k, y0 + 2)], LIGHT, (170, 100, 0), 2)
    L.glow((x0 + x1) / 2, y0 - 0.2 * k, 0.3 * k, LIGHT, 110)


def hole(L, pts, rim=3):
    L.poly(pts, PAPER, DARK, rim)


def dark_plates(B, L):
    x0, y0, x1, y1 = B.tbb()
    k = B.k
    ph = (y1 - y0)
    r = min(0.2 * k, ph * 0.4) if ph > 0 else 0.1 * k
    n = 4
    for i in range(n):
        x = x0 + (x1 - x0) * (0.18 + 0.64 * i / (n - 1))
        y = y0 + (y1 - y0) * 0.45
        hole(L, [(x + math.cos(a) * r * 1.15, y + math.sin(a) * r) for a in [j * math.pi / 3 + 0.5 for j in range(6)]])
        L.line([(x - r * 0.4, y), (x + r * 0.4, y)], DARK, 2)


def dark_ink(B, L):
    x0, y0, x1, y1 = B.tbb()
    k = B.k
    cx, cy = x0 + (x1 - x0) * 0.55, y1 + 0.02 * k
    L.ell(cx, cy + 0.08 * k, 0.2 * k, 0.15 * k, DARK, (40, 10, 80), 2)
    for i in range(2):
        L.line(wave(cx - 0.1 * k + i * 0.2 * k, cy + 0.2 * k, cx - 0.1 * k + i * 0.2 * k + 0.05 * k, cy + 0.55 * k, 0.04 * k, 8), sub(DARK, 190), 3)
    for x, y in B.back(3, 0.3, 0.7):
        hole(L, [(x - 0.14 * k, y + 2), (x - 0.02 * k, y - 0.4 * k), (x + 0.16 * k, y + 2)])
        L.line([(x - 0.02 * k, y - 0.34 * k), (x + 0.04 * k, y)], DARK, 1)


def dark_head(B, L):
    hs = B.head
    x0, y0, x1, y1 = B.hb()
    k = B.k
    for q in hs:
        L.poly(q["pts"], PAPER, DARK, 4)
    L.ell(x0 + (x1 - x0) * 0.78, y0 + (y1 - y0) * 0.3, 0.05 * k, 0.04 * k, None, DARK, 2)
    L.line([(x0 + (x1 - x0) * 0.62, y0 + (y1 - y0) * 0.2), (x0 + (x1 - x0) * 0.92, y0 + (y1 - y0) * 0.42)], DARK, 2)
    L.ell(x0 + (x1 - x0) * 0.82, y1 - (y1 - y0) * 0.2, 0.09 * k, 0.05 * k, DARK)


def dark_feelers(B, L):
    hs = B.horns or B.head
    x0, y0, x1, y1 = bbox(hs)
    k = B.k
    for i, (dx, dy) in enumerate([(0.55, -0.55), (0.25, -0.75), (0.75, -0.25)]):
        sx, sy = x0 + (x1 - x0) * (0.55 + 0.15 * i), y0 + 2
        pts = wave(sx, sy, sx + dx * k, sy + dy * k, 0.07 * k, 14, i)
        L.line(pts, DARK, 4)
        ex, ey = pts[-1]
        L.ell(ex, ey, 0.045 * k, 0.045 * k, PAPER, DARK, 3)


def blood_blade(B, L):
    tip, d, c, th = B.tail_tip()
    k = B.k
    nx, ny = -d[1], d[0]
    ln, wd = 0.62 * k, max(0.09 * k, th * 0.7)
    base = tip
    far = (tip[0] + d[0] * ln, tip[1] + d[1] * ln)
    pts = [(base[0] + nx * wd, base[1] + ny * wd), (far[0] + d[0] * 0.05 * k, far[1] + d[1] * 0.05 * k), (base[0] - nx * wd, base[1] - ny * wd)]
    L.poly(pts, BLOOD, BLOOD_DEEP, 3)
    L.line([base, far], BLOOD_DEEP, 3)
    mx, my = (base[0] + far[0]) / 2, (base[1] + far[1]) / 2
    L.poly([(mx - 4, my + wd), (mx, my + wd + 0.22 * k), (mx + 4, my + wd)], BLOOD)
    L.ell(mx, my + wd + 0.24 * k, 5, 5, BLOOD)


def drip(L, x, y, h, w=4):
    L.line([(x, y), (x, y + h)], BLOOD, w)
    L.ell(x, y + h, w * 1.1, w * 1.1, BLOOD)


def blood_pouch(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    cx, cy = x0 + (x1 - x0) * 0.45, y1 + 0.06 * k
    r = max(0.2 * k, (x1 - x0) * 0.27)
    L.ell(cx, cy, r, r * 1.1, BLOOD, BLOOD_DEEP, 3)
    L.ell(cx - r * 0.35, cy - r * 0.35, r * 0.28, r * 0.18, (255, 200, 205))
    L.line([(cx - r * 0.4, cy + r * 0.3), (cx, cy + r * 0.9), (cx + r * 0.4, cy + r * 0.3)], BLOOD_DEEP, 2)
    drip(L, cx + r * 0.2, cy + r * 1.1, 0.2 * k)


def blood_frill(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    ox, oy = x0 + (x1 - x0) * 0.15, y0 + (y1 - y0) * 0.3
    fan(L, ox, oy, math.radians(70), math.radians(175), 0.75 * k, 7, sub(BLOOD, 215), BLOOD_DEEP, True, 2)
    for a in (100, 130, 155):
        r = math.radians(a)
        L.line([(ox + math.cos(r) * 0.3 * k, oy - math.sin(r) * 0.3 * k), (ox + math.cos(r + 0.1) * 0.6 * k, oy - math.sin(r + 0.1) * 0.6 * k)], (255, 150, 160), 1)


def blood_seams(B, L):
    pts = B.back(14, 0.04, 0.96)
    k = B.k
    L.line([(x, y + 0.08 * k + math.sin(i) * 0.03 * k) for i, (x, y) in enumerate(pts)], BLOOD, 5)
    for i in (2, 5, 8, 11):
        if i < len(pts):
            drip(L, pts[i][0], pts[i][1] + 0.1 * k, 0.16 * k + 0.05 * k * (i % 3))


def blood_eye(B, L):
    x0, y0, x1, y1 = B.hb()
    k = B.k
    cx, cy = x0 + (x1 - x0) * 0.72, y0 + (y1 - y0) * 0.35
    L.ell(cx, cy, 0.17 * k, 0.15 * k, sub(BLOOD, 235), BLOOD_DEEP, 3)
    L.ell(cx, cy, 0.06 * k, 0.06 * k, (250, 235, 235), BLOOD_DEEP, 2)
    for a in (-0.5, -0.1, 0.3):
        L.line([(cx + 0.2 * k, cy), (cx + 0.5 * k, cy + a * k * 0.7)], BLOOD, 3)
    for a in (-0.5, 0.0, 0.4):
        L.ell(cx + 0.6 * k, cy + a * k * 0.8, 3, 3, BLOOD)


def ghost(L, pts, a_fill=70, a_line=210, w=2):
    L.poly(pts, sub(SHADOW, a_fill), sub(SHADOW, a_line), w)


def shadow_base(B, L):
    for q in B.polys:
        L.d.line(q["pts"] + [q["pts"][0]], fill=SHADOW + (255,), width=3, joint="curve")


def shadow_legs(B, L):
    shadow_base(B, L)
    k = B.k
    for q in B.legs:
        ghost(L, shift(q["pts"], -0.3 * k, 0.03 * k))
    x, y = mid(B.legs[0]["pts"])
    L.dashed([(x, y), (x - 0.36 * k, y + 0.03 * k)], sub(SHADOW, 200), 2, 4, 4)


def shadow_flank(B, L):
    shadow_base(B, L)
    k = B.k
    for q in B.torso:
        ghost(L, shift(q["pts"], -0.22 * k, 0.16 * k), 60, 200)


def shadow_tail(B, L):
    shadow_base(B, L)
    k = B.k
    for q in B.tail:
        ghost(L, shift(q["pts"], -0.5 * k, 0.28 * k))
    tip, d, c, th = B.tail_tip()
    L.dashed([tip, (tip[0] - 0.5 * k, tip[1] + 0.28 * k)], sub(SHADOW, 200), 2, 4, 4)


def shadow_smoke(B, L):
    shadow_base(B, L)
    x0, y0, x1, y1 = B.hb()
    k = B.k
    ox, oy = x0 + (x1 - x0) * 0.2, y0 + (y1 - y0) * 0.3
    for i in range(7):
        a = math.radians(70 + i * 18)
        r = 0.2 * k + 0.5 * k * (0.5 + 0.5 * math.sin(i * 1.7))
        cx, cy = ox + math.cos(a) * r, oy - math.sin(a) * r
        L.ell(cx, cy, 0.14 * k, 0.1 * k, sub(SHADOW, 90), sub(SHADOW, 210), 2)
        L.ell(cx - 0.12 * k, cy - 0.05 * k, 0.07 * k, 0.05 * k, None, sub(SHADOW, 150), 1)


def shape_fore(B, L):
    k = B.k
    for q in B.fore:
        L.poly(q["pts"], GOLD, (150, 100, 0), 2)
        cx, cy = mid(q["pts"])
        L.line([(cx, bbox([q])[1] + 3), (cx, bbox([q])[3] - 3)], GOLD_HI, 3)
        x0, y0, x1, y1 = bbox([q])
        alt = [(x0 + (x1 - x0) * 0.2, y0), (x0 + (x1 - x0) * 0.8, y0), (x0 + (x1 - x0) * 0.5, y1 + 0.55 * k)]
        L.dashed(alt + [alt[0]], GOLD, 2, 6, 4)
        L.glow(cx, y1, 0.2 * k, GOLD, 100)


def shape_tail(B, L):
    k = B.k
    for q in B.tail:
        L.poly(q["pts"], GOLD, (150, 100, 0), 2)
    tip, d, c, th = B.tail_tip()
    far = [(tip[0] + d[0] * t * 0.7 * k, tip[1] + d[1] * t * 0.7 * k + math.sin(t * 6) * 0.07 * k) for t in [i / 10 for i in range(11)]]
    L.dashed(far, GOLD, 3, 7, 4)
    r = 0.18 * k
    L.dashed([(tip[0] + d[0] * 0.2 * k + r * math.cos(a), tip[1] + d[1] * 0.2 * k - 0.5 * k + r * math.sin(a)) for a in [j * math.pi / 6 for j in range(13)]], GOLD, 2, 5, 4)
    L.glow(tip[0], tip[1], 0.25 * k, GOLD, 110)


def shape_crest(B, L):
    hs = B.horns or B.head
    x0, y0, x1, y1 = bbox(hs)
    k = B.k
    cx = (x0 + x1) / 2
    blob = [(cx + math.cos(a) * (0.2 + 0.07 * math.sin(a * 3)) * k, y0 - 0.1 * k + math.sin(a) * 0.22 * k) for a in [j * math.pi / 8 for j in range(16)]]
    L.poly(blob, GOLD, (150, 100, 0), 2)
    L.dashed([(cx - 0.1 * k, y0 - 0.2 * k), (cx - 0.3 * k, y0 - 0.6 * k), (cx + 0.05 * k, y0 - 0.7 * k)], GOLD, 3, 6, 4)
    L.ell(cx + 0.1 * k, y0 - 0.12 * k, 0.05 * k, 0.04 * k, GOLD_HI)
    L.glow(cx, y0 - 0.1 * k, 0.3 * k, GOLD, 110)


def shape_veins(B, L):
    x0, y0, x1, y1 = B.tbb()
    k = B.k
    for j in range(3):
        y = y0 + (y1 - y0) * (0.25 + 0.25 * j)
        L.line(wave(x0 + 0.05 * (x1 - x0), y, x1 - 0.05 * (x1 - x0), y + 0.02 * k, 0.04 * k, 20, j), GOLD, 3)
    for i in range(3):
        x = x0 + (x1 - x0) * (0.25 + 0.25 * i)
        y = y0 + (y1 - y0) * 0.5
        L.poly([(x + math.cos(a) * 0.15 * k, y + math.sin(a) * 0.13 * k) for a in [j * math.pi / 3 for j in range(6)]], sub(GOLD, 215), (150, 100, 0), 2)


# ---------------------------------------------------------------- the schools
# (key, label, what it needs (shown when a body lacks it), feature test, draw)
# in the order of design section 2's "chosen by"; the unranked extras follow, marked with None rank.

R = lambda *keys: (lambda f: all(f[k] for k in keys))

SCHOOLS = [
    ("stone", "Stone", STONE, "grey, with ember seams: faceted, stacked, quarried", [
        ("tail club", "a club-tipped tail", R("clubtail"), stone_tail_club),
        ("digging spades", "digging limbs", R("dig"), stone_spades),
        ("crusted forelimbs", "strike limbs", R("strike"), stone_crusted),
        ("seam-lit ridge", "a back", R("back"), stone_ridge),
        ("shoulder plates", "plate hide", R("plates"), stone_plates),
    ]),
    ("fire", "Fire", FIRE, "ember orange, emissive: tapering, venting, flame-tipped", [
        ("throat sac", "a forward head", R("forward"), fire_throat),
        ("cinder tail tip", "a tail", R("tail"), fire_tail),
        ("shimmer horns", "a crown", R("crown"), fire_horns),
        ("flank vents", "a long torso", R("flank"), fire_flanks),
        ("gill slits", "a head", R("head"), fire_gills),
    ]),
    ("air", "Air", AIR, "pale blue-white, translucent: long, vaned, fanned", [
        ("wing-fans", "wings", R("wings"), air_wings),
        ("vane tail", "a tail", R("tail"), air_vane),
        ("lifting frill", "a frill or crest", R("frill"), air_frill),
        ("bellows sac", "a forward head", R("forward"), air_bellows),
    ]),
    ("light", "Light", LIGHT, "warm amber, not the player's cream: radial, haloed", [
        ("halo", "a long neck or crest", lambda f: f["longneck"] or f["frill"], light_halo),
        ("lure on a stalk", "a forward head", R("forward"), light_lure),
        ("facet plates", "plate hide", R("plates"), light_facets),
        ("flank lanterns", "a torso", R("flank"), light_lanterns),
        ("crystal crest", "a crown", R("crown"), light_crest),
    ]),
    ("dark", "Dark", DARK, "deep violet, read by its holes: cut-outs, hollows", [
        ("void-cut plates", "plates or a shell", R("plates"), dark_plates),
        ("ink sac and fins", "fins or water", R("fins"), dark_ink),
        ("feelers", "crown feelers", R("feelers"), dark_feelers),
        ("hollow head", "a head", R("head"), dark_head),
    ]),
    ("blood", "Blood", BLOOD, "glossy crimson: wet, soft, weeping seams", [
        ("blade tail", "a blade tail tip", R("bladetail"), blood_blade),
        ("throat pouch", "a forward head", R("forward"), blood_pouch),
        ("veined frill", "a frill or fins", lambda f: f["frill"], blood_frill),
        ("weeping seams", "a back", R("back"), blood_seams),
        ("eye sinuses", "eyes", R("head"), blood_eye),
    ]),
    ("shadow", "Shadow", SHADOW, "near-black, read by its copy: a lagging second outline", [
        ("shadow tail", "a tail", R("tail"), shadow_tail),
        ("lagging legs", "legs", R("legs"), shadow_legs),
        ("smoke frills", "a frill or crest", R("frill"), shadow_smoke),
        ("ghost flank", "a long torso", R("flank"), shadow_flank),
    ]),
    ("shape", "Shape", GOLD, "gold, liquid: an unstable outline, a part that reforms", [
        ("gold-running forelimbs", "strike limbs", R("strike"), shape_fore),
        ("gold tail", "a tail", R("tail"), shape_tail),
        ("liquid crest", "a crest", R("crown"), shape_crest),
        ("gold veins", "a hide", R("back"), shape_veins),
    ]),
]

# which looks are in the school's "chosen by" order (design section 2); the rest are extras
RANKED = {
    "stone": 5, "fire": 4, "air": 4, "light": 4, "dark": 4, "blood": 4, "shadow": 4, "shape": 4,
}


def choose(key, looks, feats):
    """The look the rule picks, and what it skipped on the way."""
    ranked = looks[: RANKED[key]]
    skipped = []
    for lk in ranked:
        if lk[2](feats):
            return lk, skipped
        skipped.append(lk)
    return None, skipped


# ---------------------------------------------------------------- cells

FONT = bs.SMALL
BOLD = bs.BOLD
try:
    from PIL import ImageFont

    F9 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 10)
    F11 = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 11)
    F12B = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 12)
    F20B = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 22)
    F14B = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 16)
except Exception:
    F9 = F11 = F12B = F20B = F14B = FONT

TEXT_H = 36


def render_art(c, look_fn, w, h):
    """The body in grey with one look drawn on it, as an RGB image w x h (1x)."""
    W, H = w * SS, (h - TEXT_H) * SS
    B = Body(c, W, H, bottom=6 * SS, top=0)
    img = Image.new("RGBA", (W, H), PAPER + (255,))
    d = ImageDraw.Draw(img)
    # ground line
    d.line([8 * SS, B.base, W - 8 * SS, B.base], fill=(215, 210, 198), width=SS)
    order = {"torso": 0, "tail": 0, "limb": 0, "foot": 0, "head": 1}
    for q in sorted(B.polys, key=lambda q: order.get(q["tag"], 0)):
        col = BODY_HEAD if q["tag"] == "head" else BODY
        d.polygon(q["pts"], fill=col)
    for q in B.polys:
        d.line(q["pts"] + [q["pts"][0]], fill=BODY_EDGE, width=SS, joint="curve")
    if look_fn is not None:
        L = Layer(W, H)
        look_fn(B, L)
        img = Image.alpha_composite(img, L.img)
    return img.convert("RGB").resize((w, h - TEXT_H), Image.LANCZOS), B


def cell(c, look, role, note, w, h, school_col, fallback=None):
    art, _ = render_art(c, look[3], w, h)
    im = Image.new("RGB", (w, h), PAPER)
    im.paste(art, (0, 0))
    d = ImageDraw.Draw(im)
    d.text((8, h - TEXT_H + 3), look[0], fill=(25, 25, 30), font=F12B)
    d.text((8, h - TEXT_H + 19), note, fill=(110, 110, 118), font=F9)
    d.rectangle([0, 0, w - 1, h - 1], outline=(224, 220, 210))
    return im


def trim(text, font, maxw):
    if font.getlength(text) <= maxw:
        return text
    while text and font.getlength(text + "...") > maxw:
        text = text[:-1]
    return text + "..."


# ---------------------------------------------------------------- the sheet

LABEL_W, CELL_W, CELL_H = 210, 268, 196
MINI_W = 156
HEAD_H, FOOT_H = 112, 138


def main():
    src = _args[0] if _args else "target/contact"
    dst = _args[1] if len(_args) > 1 else "docs/world/creatures/magic"
    os.makedirs(dst, exist_ok=True)
    cells = [c for c in bsil.read_dump(os.path.join(src, "bred_underfall.txt")) if not c["name"]]
    bodies = pick_bodies(cells)
    feats = []
    for c, role in bodies:
        B = Body(c, 400, 300)
        feats.append(B.f)

    cols = 3 * CELL_W + 3 * MINI_W
    Wt = LABEL_W + cols
    Ht = HEAD_H + len(SCHOOLS) * CELL_H + FOOT_H
    sheet = Image.new("RGB", (Wt, Ht), PAPER)
    d = ImageDraw.Draw(sheet)
    d.text((14, 12), "Creature magic: each school's looks on three bodies", fill=(20, 20, 20), font=F20B)
    d.text((14, 40), "Eight schools, from docs/world/creatures/magic/design.md. Each cell is the look the choosing rule (section 3) draws on that body;", fill=(80, 80, 88), font=F11)
    d.text((14, 56), "where the school's first choice needs a part the body lacks, the rule falls to the next and the cell says what it skipped.", fill=(80, 80, 88), font=F11)

    # column heads
    for i, (c, role) in enumerate(bodies):
        x = LABEL_W + i * CELL_W
        d.text((x + 8, HEAD_H - 26), role, fill=(30, 30, 36), font=F12B)
        d.text((x + 8, HEAD_H - 12), f"Underfall {c['idx']}: " + trim(", ".join(c["desc"].split(", ")[:1] + c["desc"].split(", ")[4:6]), F9, CELL_W - 80), fill=(120, 120, 128), font=F9)
    x4 = LABEL_W + 3 * CELL_W
    d.text((x4 + 8, HEAD_H - 24), "other looks of the school", fill=(30, 30, 36), font=F12B)
    d.text((x4 + 8, HEAD_H - 11), "on whichever body has the part", fill=(120, 120, 128), font=F9)

    report = []
    for ri, (key, name, col, lang, looks) in enumerate(SCHOOLS):
        y = HEAD_H + ri * CELL_H
        d.rectangle([0, y, Wt - 1, y + CELL_H - 1], outline=(224, 220, 210))
        d.rectangle([0, y, LABEL_W - 1, y + CELL_H - 1], fill=(244, 242, 236))
        d.rectangle([14, y + 16, 54, y + 56], fill=col, outline=(60, 60, 60))
        if key == "dark":
            d.ellipse([26, y + 28, 42, y + 44], fill=PAPER)
        d.text((66, y + 22), name, fill=(20, 20, 20), font=F14B)
        # wrap the language line
        words, line, yy = lang.split(" "), "", y + 70
        for w_ in words:
            if F9.getlength(line + " " + w_) > LABEL_W - 24:
                d.text((14, yy), line.strip(), fill=(95, 95, 102), font=F9)
                yy += 13
                line = ""
            line += " " + w_
        d.text((14, yy), line.strip(), fill=(95, 95, 102), font=F9)
        used = set()
        order_txt = " > ".join(l[0] for l in looks[:4 if key != "stone" else 5])
        # the choosing order, wrapped
        yy += 22
        d.text((14, yy), "chosen by:", fill=(40, 40, 46), font=F9)
        yy += 13
        line = ""
        for w_ in order_txt.split(" "):
            if F9.getlength(line + " " + w_) > LABEL_W - 24:
                d.text((14, yy), line.strip(), fill=(95, 95, 102), font=F9)
                yy += 12
                line = ""
            line += " " + w_
        d.text((14, yy), line.strip(), fill=(95, 95, 102), font=F9)

        # the three bodies
        for bi, ((c, role), f) in enumerate(zip(bodies, feats)):
            lk, skipped = choose(key, looks, f)
            if lk is None:
                continue
            used.add(lk[0])
            if skipped:
                note = "falls from " + skipped[0][0] + ", needs " + skipped[0][1]
                note = trim(note + (f" (+{len(skipped) - 1})" if len(skipped) > 1 else ""), F9, CELL_W - 16)
            else:
                note = "first choice"
            im = cell(c, lk, role, note, CELL_W, CELL_H, col)
            sheet.paste(im, (LABEL_W + bi * CELL_W, y))
            report.append((key, role, lk[0], [s[0] for s in skipped]))

        # the fourth column: up to three looks no body chose, on a body that has the part
        extras = [l for l in looks if l[0] not in used]
        shown = 0
        for lk in extras:
            if shown == 3:
                break
            bi = next((i for i, f in enumerate(feats) if lk[2](f)), None)
            note = "other look, " + bodies[bi if bi is not None else 0][1].split()[-1]
            if bi is None:
                bi = 0
                note = "no body has it; on walker"
            im = cell(bodies[bi][0], lk, bodies[bi][1], trim(note, F9, MINI_W - 14), MINI_W, CELL_H, col)
            sheet.paste(im, (x4 + shown * MINI_W, y))
            shown += 1

    # footer
    fy = HEAD_H + len(SCHOOLS) * CELL_H
    d.line([0, fy, Wt, fy], fill=(150, 150, 150), width=2)
    d.text((14, fy + 10), "Known faults of this sheet", fill=(20, 20, 20), font=F14B)
    faults = [
        "Boxes, not the game's drawing. The grey bodies are the generator's boxes as the silhouette sheets draw them; the game draws no creature magic today (design K section 4), so none of this exists on screen yet.",
        "Side view only, nose to the right. A halo, a throat sac or a ghost outline also has to read from the front and from above; this does not show it.",
        "The indicator shapes are schematic: where a look sits and roughly how big, not what it is built from. Motion (a vent opening, a halo brightening) and the matching ground mark are not drawn.",
        "The palette is a starting set and is the Look lead's to settle (design section 6): dark, shadow and blood are all violet-leaning in the player's classes; here dark is violet read by its holes, shadow is near-black read by its copy, blood is crimson.",
        "Each cell shows the rule's first choice; the seeded chance of taking the second (section 3) is not drawn. The three bodies are Underfall 6, 13 and 2; none of them has wings, a frill, fins, a club or blade tail, or plate hide, so those looks appear only in the right-hand column, drawn on a body that lacks the part where marked.",
    ]
    yy = fy + 36
    for t in faults:
        words, line = t.split(" "), ""
        for w_ in words:
            if F11.getlength(line + " " + w_) > Wt - 40:
                d.text((20, yy), line.strip(), fill=(60, 60, 68), font=F11)
                yy += 14
                line = ""
            line += " " + w_
        d.text((20, yy), line.strip(), fill=(60, 60, 68), font=F11)
        yy += 18

    out = os.path.join(dst, "sheet.png")
    sheet.save(out)
    print(out, sheet.size)
    for r in report:
        print(r)


if __name__ == "__main__":
    main()
