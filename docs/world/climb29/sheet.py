"""The start of the climb on paper: reads the tables of `underfall/seam.rs`,
prints gaps, rises, turns and clearances, draws `sheet.png`.
    python3 docs/world/climb29/sheet.py   (needs Pillow)"""
import math, os, re
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = open(os.path.join(HERE, "../../../crates/sim/src/underfall/seam.rs")).read()
num = r"\s*(-?\d+)\s*"
block = SRC.split("pub const STONES")[1].split("];")[0]
STONES = []
for l in block.splitlines():
    l = l.strip()
    m = re.match(r"disc\(\(" + num + "," + num + r"\)," + num + "," + num + "," + num, l)
    if m:
        x, z, top, r, deep = map(int, m.groups()); STONES.append((x, z, top, r, deep))
    elif l.startswith("long("):
        v = list(map(int, re.findall(r"-?\d+", l.split("//")[0]))); STONES.append((v[0], v[1], v[2], v[3], v[-1]))
SLABS = [tuple(map(int, m)) for m in re.findall(r"slab\(\(" + num + "," + num + r"\)," + num + "," + num + "," + num + ",", SRC)]
FALL = (-1600, 2000, 58600)  # rent::GREAT at the lake: 36 m wide about x 200, its face at z 58600
ARRIVE = (300, 54000)
A1, A2, A2b, R0, R1, B1, B2, B3, B4, R2 = STONES[:10]
S1, S2 = SLABS[0], SLABS[1]
hd = lambda a, b: math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
d = lambda a, b: math.hypot(a[0] - b[0], a[1] - b[1])
def sq(p, s):  # a disc's rim to a slab's side
    return math.hypot(max(abs(p[0] - s[0]) - s[2], 0), max(abs(p[1] - s[1]) - s[2], 0)) - p[3]
ds = lambda a, b: d(a, b) - a[3] - b[3]
s1 = lambda z: (S1[0], S1[1], z)
row = [("grass", ARRIVE + (125,), None), ("A1", A1, d(ARRIVE, A1) - A1[3] ), ("A2", A2, min(ds(A1, A2), ds(A1, A2b))),
       ("R0", R0, min(ds(A2, R0), ds(A2b, R0))), ("slab, foot", s1(545), sq(R0, S1)), ("R1", R1, sq(R1, S1)),
       ("B1", B1, ds(R1, B1)), ("B2", B2, ds(B1, B2)), ("B3", B3, ds(B2, B3)), ("B4", B4, ds(B3, B4)), ("R2", R2, ds(B4, R2)),
       ("slab 2", (S2[0], S2[1], 5060), sq(R2, S2))]
if __name__ == "__main__":
    print("| to | place (cm) | top | gap m | rise m | turn there |\n| --- | --- | --- | --- | --- | --- |")
    for i, (n, p, g) in enumerate(row):
        t = ""
        if 0 < i < len(row) - 1:
            t = "%+.0f" % ((hd(p, row[i + 1][1]) - hd(row[i - 1][1], p) + 180) % 360 - 180)
        r = "" if i == 0 else "%.2f" % ((p[2] - (4600 if n == "R1" else row[i - 1][1][2])) / 100)
        if n == "R1": r = "0 (40.55 by the slab)"
        print(f"| {n} | ({p[0]}, {p[1]}) | {p[2]} | {'' if g is None else '%.2f' % (g / 100)} | {r} | {t} |")
    print("\nrim to the shaft of slab 1, m:", ", ".join("%s %.1f" % (n, sq(p, S1) / 100) for n, p in zip("R1 B1 B2 B3 B4 R2".split(), (R1, B1, B2, B3, B4, R2))))
    print("clear of the fall's face, m: slab %.1f, " % ((FALL[2] - S1[1] - S1[2]) / 100) + ", ".join("%s %.1f" % (n, (FALL[2] - p[1] - p[3]) / 100) for n, p in (("R0", R0), ("R1", R1), ("B1", B1), ("B2", B2))))
    K, X0, Z1 = 22, -2700, 58950
    W, H = int(58 * K), int(56 * K)
    to = lambda x, z: ((x - X0) / 100 * K, (Z1 - z) / 100 * K)
    im = Image.new("RGB", (W, H), (22, 52, 66)); g = ImageDraw.Draw(im, "RGBA")
    F = ImageFont.load_default(17); f2 = ImageFont.load_default(14)
    a, b = to(FALL[0], 60000), to(FALL[1], FALL[2]); g.rectangle([a, b], fill=(215, 230, 245)); g.text((b[0] - 480, b[1] + 6), "the fall's face, z 586; 4 m clear of it", fill="white", font=F)
    a, b = to(FALL[0], FALL[2] - 400), to(FALL[1], FALL[2] - 400); g.line([a, b], fill=(215, 230, 245, 120), width=1)
    def ring(p, fill, line, name=None, off=(0, 0)):
        x, y = to(p[0], p[1]); r = p[3] / 100 * K
        g.ellipse([x - r, y - r, x + r, y + r], fill=fill, outline=line, width=2)
        if name: g.text((x - 14 + off[0], y - 20 + off[1]), f"{name}\n{p[2]/100:.1f}", fill="white", font=F)
    ring((300, 54000, 125, 700), (60, 110, 60, 255), (90, 150, 90))
    for l in re.findall(r"disc\(\(" + num + "," + num + r"\)," + num + "," + num, SRC.split("pub const LIPS")[1].split("];")[0]):
        ring(tuple(map(int, l)), (120, 110, 90, 160), (150, 140, 120))
    for p, n in ((A1, "A1"), (A2b, None), (A2, "A2"), (R0, "R0")): ring(p, (150, 120, 90, 255), (240, 210, 170), n)
    up = [(R1, "R1"), (B1, "B1"), (B2, "B2"), (B3, "B3"), (B4, "B4"), (R2, "R2")]
    for p, n in up: ring(p, (120, 170, 220, 70), (150, 200, 250), n, (0, -30) if n == "B4" else (0, 0))
    for s in (S1, S2):
        for by, c in ((50, (255, 255, 120, 90)), (0, (255, 255, 120, 255))):
            a, b = to(s[0] - s[2] - by, s[1] + s[2] + by), to(s[0] + s[2] + by, s[1] - s[2] - by); g.rectangle([a, b], outline=c, width=2)
    g.text(to(S1[0] - 250, S1[1] + 60), "slab 1\n5.4 to 46", fill=(255, 255, 160), font=F)
    g.text(to(S2[0] - 250, S2[1] + 60), "slab 2", fill=(255, 255, 160), font=F)
    g.line([to(*ARRIVE), to(200, 58600)], fill=(255, 120, 120), width=2)
    g.text(to(330, 54180), "arrives here; red: the line of sight to the fall's middle", fill=(255, 170, 170), font=F)
    way = [r[1] for r in row]
    g.line([to(p[0], p[1]) for p in way], fill=(255, 255, 255, 150), width=2)
    g.text((10, H - 70), "Top down, map metres; +x left to right, +z (the fall) up. To somebody facing the fall, +x is the LEFT.\nBrown: at the bottom. Blue: 46 to 51 m up. Yellow: a slab's shaft, and half a metre round it.\nDull rings: low lips in the water.", fill="white", font=f2)
    im.save(os.path.join(HERE, "sheet.png"))
