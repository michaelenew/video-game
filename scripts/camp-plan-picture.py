#!/usr/bin/env python3
"""Top-down sketch of the camp before the hunt (docs/design/plans/camp-before-the-hunt.md).

Every coordinate is the simulation's own: the tables come from
`cargo run -p sim --example camp_plan -- dump` (the wall, the tents, the
hunters, the yard's rows, the road, ...), in metres in the yard's frame:
x east, z south (the wall is at the top), the yard at the origin. The two
things that are PROPOSED and not yet in the tables are written below: the
Span (docs/design/plans/camp-shelf.md section 3) and the through road.

    python3 scripts/camp-plan-picture.py [out.png]

Needs Pillow. Builds nothing but `-p sim`'s example (one cargo at a time).
"""
import json, math, os, subprocess, sys
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "docs/design/plans/camp-before-the-hunt.png")

env = dict(os.environ, RUSTUP_TOOLCHAIN="stable-x86_64-unknown-linux-gnu")
raw = subprocess.run(
    [os.path.join(ROOT, "scripts/cargo.sh"), "run", "-q", "--release", "-p", "sim", "--example", "camp_plan", "--", "dump"],
    cwd=ROOT, env=env, check=True, capture_output=True, text=True).stdout
T = json.loads(raw[raw.index("{"):])

# ---- proposed, not in the tables yet -------------------------------------
# The Span (camp-shelf.md section 3), boxes (x0, x1, top y), z -28..-24; the
# gap x 16..25; E1/E2 dropped (they are a way UP, section 3 of the plan).
SPAN = [(-4, 0, 2.3, "S1"), (0, 4, 4.6, "S2"), (4, 15.4, 7.0, "D1"), (25.6, 37, 9.0, "D2"), (37, 43, 9.0, "pad")]
GAP = (16.0, 25.0)
SPAN_Z = (-28.0, -24.0)
# The through road, east to west (the same points as `camp_plan walk`), with
# the measured seconds from the arrival at 7.1 m/s.
THROUGH = [(72, -20), (51, -19.5), (-4, -19.5), (-32, -19.5), (-33, -2), (-46, -7), (-57, -8), (-62, -8), (-62, 24),
           (-96, 42), (-130, 52), (-177, 58)]
STOPS = [  # (number, point, measured seconds from the arrival, label)
    (1, (72, -20), 0.0, "arrive on the rise"),
    (2, (10, -19.5), 8.0, "the Span"),
    (3, (-20, -19.5), 12.0, "the yard, through its fence"),
    (4, (-33, -2), 17.0, "the mouth: teacher, board"),
    (5, (-46, -7), 19.0, "tents, fire"),
    (6, (-57, -8), 20.6, "the five veterans"),
    (7, (-62, 24), 25.7, "the road's bend"),
    (8, (-177, 58), 43.0, "the saddle"),
]

S = 6.0                      # pixels per metre
X0, X1, Z0, Z1 = -190, 128, -64, 88
W, H = int((X1 - X0) * S), int((Z1 - Z0) * S)
MARGIN_B = 230
img = Image.new("RGB", (W, H + MARGIN_B), (236, 232, 218))
d = ImageDraw.Draw(img, "RGBA")
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
f_s, f_m, f_b, f_h = (ImageFont.truetype(FONT, 13), ImageFont.truetype(FONT, 16),
                      ImageFont.truetype(BOLD, 17), ImageFont.truetype(BOLD, 22))


def P(x, z):
    return ((x - X0) * S, (z - Z0) * S)


def rect(x0, z0, x1, z1, fill, outline=None, w=1):
    (a, b), (c, e) = P(x0, z0), P(x1, z1)
    d.rectangle([a, b, c, e], fill=fill, outline=outline, width=w)


def turned(x, z, half, wide, yaw, fill, outline):
    a = math.radians(yaw)
    ux, uz, vx, vz = math.cos(a), math.sin(a), -math.sin(a), math.cos(a)
    pts = [(x + sx * half * ux + sz * wide * vx, z + sx * half * uz + sz * wide * vz)
           for sx, sz in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    d.polygon([P(*p) for p in pts], fill=fill, outline=outline)


def text(x, z, s, font=f_s, fill=(40, 36, 30), anchor="la", halo=True):
    px, pz = P(x, z)
    if halo:
        for dx in (-1, 0, 1):
            for dz in (-1, 0, 1):
                d.text((px + dx, pz + dz), s, font=font, fill=(236, 232, 218, 230), anchor=anchor)
    d.text((px, pz), s, font=font, fill=fill, anchor=anchor)


# ---- land -----------------------------------------------------------------
# The walkable ground inside the edge (ridges), the level pad, the stream.
ring = [P(x, z) for x, z in T["ridges"]]
d.rectangle([0, 0, W, H], fill=(214, 210, 192))
lv = T["level"]
rect(lv[0], lv[1], lv[2], lv[3], (226, 222, 204))
d.line([P(x, z) for x, z in T["stream"]], fill=(150, 185, 205), width=int(3 * S))
d.line([P(x, z) for x, z in T["road"]], fill=(190, 160, 120), width=int(4 * S))   # today's road
# the edge ridges, as a shaded line
d.line(ring, fill=(120, 120, 100, 200), width=4)

# ---- the city's wall --------------------------------------------------------
for x0, z0, x1, z1, top in T["walls"]:
    d.polygon([P(x0, z0), P(x1, z1), P(x1, z1 - 10), P(x0, z0 - 10)], fill=(150, 146, 138), outline=(90, 86, 80))
for x, z, half, proud, top in T["towers"]:
    rect(x - half, z - proud, x + half, z, (120, 116, 110), (70, 66, 60))
text(-185, -38, "THE CITY'S WALL, 24 to 31 m high (its batter and buttresses are a stair to 17 m)", f_m, (70, 66, 60))
text(-62, -47, "shut gate", f_s, (70, 66, 60), "ma")

# ---- the camp ---------------------------------------------------------------
for k, x0, z0, x1, z1, y in T["camp_rows"]:
    if k in ("Forecourt",) and x0 > -100 and z0 < 0:
        rect(x0, z0, x1, z1, (205, 200, 186))
    elif k in ("LowWall", "Pier") and x0 > -100:
        rect(x0, z0, x1, z1, (130, 126, 118))
for x, z, half, wide, yaw in T["tents"]:
    turned(x, z, half, wide, yaw, (176, 150, 110, 230), (96, 76, 50))
for k, x, z, half, wide, yaw, y in T["things"]:
    if x < -100:
        continue
    if k == "Fire":
        d.ellipse([*P(x - 1.2, z - 1.2), *P(x + 1.2, z + 1.2)], fill=(230, 120, 40), outline=(120, 50, 10))
    elif k in ("Table", "Log", "Woodpile", "Crate", "Barrel", "Rack"):
        turned(x, z, max(half, 0.3), max(wide, 0.3), yaw, (140, 110, 80, 200), None)
text(-46, 2.2, "fire", f_s, (150, 60, 10), "ma")

# ---- the yard ---------------------------------------------------------------
rect(-31, -16, 31, 16, (222, 216, 196), (90, 70, 40), 2)
d.line([P(-30, -5), P(-30, 5)], fill=(222, 216, 196), width=5)        # the open west mouth
for k, x0, z0, x1, z1, y in T["yard_rows"]:
    col = {"Top": (150, 144, 134), "Screen": (120, 90, 60), "Post": (100, 70, 40), "Board": (90, 60, 30)}.get(k, (120, 110, 100))
    rect(x0, z0, x1, z1, col, (60, 56, 50))
    if k == "Top":
        text((x0 + x1) / 2, (z0 + z1) / 2, "%g m" % y, f_s, (255, 255, 255), "mm", False)
text(0, 0, "THE YARD", f_m, (110, 90, 60), "mm")
text(0, 4, "class courses run here", f_s, (110, 90, 60), "mm")
tx, tz, _ = T["teacher"]
d.ellipse([*P(tx - .8, tz - .8), *P(tx + .8, tz + .8)], fill=(40, 70, 150))
text(tx + 1.2, tz - 3.4, "teacher + board", f_s, (40, 70, 150))

# ---- the five veterans ------------------------------------------------------
cls = {"Champion": ("C", (170, 40, 40)), "ShadowReaver": ("R", (60, 60, 90)), "Elementalist": ("E", (40, 130, 60)),
       "BloodMage": ("B", (140, 30, 90)), "DualMage": ("D", (80, 60, 160))}
for k, mx, mz, fac, bx, bz in T["hunters"]:
    ch, col = cls[k]
    d.ellipse([*P(bx - 2.0, bz - 2.0), *P(bx + 2.0, bz + 2.0)], fill=col, outline=(255, 255, 255), width=2)
    text(bx, bz, ch, f_b, (255, 255, 255), "mm", False)
text(-51, 15.0, "five veterans at their crafts", f_s, (60, 40, 30), "la")
text(-40, -20.5, "tents", f_s, (96, 76, 50), "ma")

# ---- PROPOSED: the Span -----------------------------------------------------
for x0, x1, top, name in SPAN:
    rect(x0, SPAN_Z[0] - (2 if name == "pad" else 0), x1, SPAN_Z[1] + (2 if name == "pad" else 0),
         (110, 100, 150, 235), (50, 40, 90), 2)
    if name in ("D1", "D2", "pad"):
        text((x0 + x1) / 2, SPAN_Z[1] + 1.0, "%s %g m" % (name, top), f_s, (60, 40, 110), "ma")
rect(GAP[0], SPAN_Z[0], GAP[1], SPAN_Z[1], (200, 70, 60, 70), (170, 40, 40), 2)
text(20.5, (SPAN_Z[0] + SPAN_Z[1]) / 2, "9 m gap", f_b, (150, 30, 30), "mm")
text(20.5, SPAN_Z[0] - 6.5, "THE SPAN (proposed): a ruined viaduct, 9 m up", f_b, (60, 40, 110), "mm")
text(20.5, SPAN_Z[0] - 3.5, "five hunters train on it; the Recruit falls short of the gap", f_s, (60, 40, 110), "mm")

# ---- markers ------------------------------------------------------------------
ax, az, _ = T["arrival"]
d.ellipse([*P(ax - 1.3, az - 1.3), *P(ax + 1.3, az + 1.3)], outline=(120, 60, 0), width=3)
text(ax + 2, az + 3, "today's arrival", f_s, (120, 60, 0), "la")
text(ax + 2, az + 6, "(the hunt road starts here)", f_s, (120, 60, 0), "la")
hx, hz = T["quarry"]
d.ellipse([*P(hx - 2, hz - 2), *P(hx + 2, hz + 2)], fill=(200, 40, 40))
text(hx, hz - 5, "the animal", f_s, (160, 30, 30), "ma")
text(-130, 64, "west road, lit stakes", f_s, (120, 60, 0), "ma")
text(-177, 48, "saddle", f_s, (120, 60, 0), "ma")

# ---- the walk ---------------------------------------------------------------------
pts = [P(x, z) for x, z in THROUGH]
d.line(pts, fill=(20, 90, 200, 255), width=6, joint="curve")
for (a, b), (c, e) in zip(pts, pts[1:]):
    L = math.hypot(c - a, e - b)
    n = max(1, int(L // (16 * S)))
    for i in range(1, n + 1):
        t = (i - .5) / n
        mx, my = a + (c - a) * t, b + (e - b) * t
        ux, uy = (c - a) / L, (e - b) / L
        d.polygon([(mx + ux * 9, my + uy * 9), (mx - ux * 6 - uy * 7, my - uy * 6 + ux * 7),
                   (mx - ux * 6 + uy * 7, my - uy * 6 - ux * 7)], fill=(255, 255, 255), outline=(20, 90, 200))
for n, (x, z), sec, label in STOPS:
    px, pz = P(x, z)
    d.ellipse([px - 13, pz - 13, px + 13, pz + 13], fill=(20, 90, 200), outline=(255, 255, 255), width=2)
    d.text((px, pz), str(n), font=f_b, fill=(255, 255, 255), anchor="mm")

# ---- title and legend --------------------------------------------------------------
text(X0 + 2, Z0 + 1.5, "The camp before the hunt: the walk (top-down; north at the top; every position from the simulation's tables)", f_h, (30, 30, 30), "la")
text(X0 + 2, Z0 + 5.5, "blue = the proposed walk, east to west, arrival on the rise to the saddle; brown = today's road and arrival (the hunt starts at the arrival)", f_m, (30, 30, 30), "la")
text(X0 + 2, Z0 + 9, "scale: 10 m = %d px.   C R E B D = the five veterans' marks (Champion, Reaver, Elementalist, Blood, Dual)" % (10 * S), f_s, (30, 30, 30), "la")
d.line([P(X0 + 2, Z0 + 13), P(X0 + 12, Z0 + 13)], fill=(30, 30, 30), width=4)

ly = H + 12
d.rectangle([0, H, W, H + MARGIN_B], fill=(250, 248, 240))
cum = {1: 0, 2: 2.8, 3: 14.7, 4: 17.0, 5: 19.0, 6: 20.6, 7: 25.7, 8: 43.0}
col_w = W // 2
for i, (n, (x, z), sec, label) in enumerate(STOPS):
    cx = 14 + (i // 4) * col_w
    cy = ly + (i % 4) * 26
    d.ellipse([cx, cy, cx + 22, cy + 22], fill=(20, 90, 200))
    d.text((cx + 11, cy + 11), str(n), font=f_b, fill=(255, 255, 255), anchor="mm")
    d.text((cx + 32, cy + 2), "%s   (measured walk: about %.0f s from the arrival)" % (label, sec), font=f_m, fill=(30, 30, 30))
d.text((14, ly + 112), "Measured with a Recruit on the real map (cargo run -p sim --example camp_plan -- walk): arrival to the bend 184 m, 25.7 s; to the saddle 305 m, 43.0 s;", font=f_s, fill=(30, 30, 30))
d.text((14, ly + 132), "today the arrival is 17.1 s from the saddle. The Span is proposed (docs/design/plans/camp-shelf.md); its E1/E2 stair is dropped here because it is a way UP.", font=f_s, fill=(30, 30, 30))
d.text((14, ly + 152), "The arrival point (72,-20) stands on a 6 m rise (the field's mounds): the camp, the yard and the Span are all below it. Trees are not drawn.", font=f_s, fill=(30, 30, 30))
img.save(OUT)
print("wrote", OUT, img.size)
