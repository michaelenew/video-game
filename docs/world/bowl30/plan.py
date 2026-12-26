"""The bowl over the Underfall from above, as a plan.

    python3 docs/world/bowl30/plan.py      (writes plan.png beside itself)

It draws the table the game is built from, `crates/sim/src/underfall/bowl.rs`,
over the land's own picture (`land.png`, from `examples/bowl_map.rs`, drawn
over x -760..760, z -430..1160 at a metre a pixel), so the two cannot differ.
Map metres, the pit's own x and z.
"""
import math, os, re
from PIL import Image, ImageDraw, ImageFont
here = os.path.dirname(os.path.abspath(__file__))
src = open(os.path.join(here, "../../../crates/sim/src/underfall/bowl.rs")).read()
def table(name):
    body = re.search(r"pub const %s: \[[^\]]*\] = \[(.*?)\];" % name, src, re.S)
    body = body or re.search(r"pub const %s: [^=]*=\s*(\(.*?\));" % name, src, re.S)
    return [tuple(int(v) / 100 for v in re.findall(r"-?\d+", row))
            for row in re.findall(r"\(([-\d,\s]+)\)", body.group(1))]
X0, Z1 = -760, 1160
im = Image.open(os.path.join(here, "land.png")).convert("RGB")
d = ImageDraw.Draw(im, "RGBA")
P = lambda p: (p[0] - X0, Z1 - p[1])
def line(points, colour, width):
    d.line([P(p) for p in points], fill=colour, width=width, joint="curve")
def disc(p, r, fill=None, outline=None, width=1):
    x, y = P(p)
    d.ellipse([x - r, y - r, x + r, y + r], fill=fill, outline=outline, width=width)
font = lambda s: ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", s)
def text(p, words, size=15):
    d.text(P(p), words, font=font(size), fill=(20, 20, 20), stroke_width=3,
           stroke_fill=(255, 255, 255), anchor="lm")
for x, z, r in table("GROVES"):
    disc((x, z), r, outline=(40, 90, 40), width=2)
for x, z, h, r in table("TREES"):
    disc((x, z), 2.5, fill=(30, 75, 30))
for x, z, r, h in table("KNOLLS"):
    disc((x, z), r, fill=(150, 146, 130), outline=(90, 85, 70))
x0, z0, x1, z1 = table("OPEN_GROUND")[0] if "OPEN_GROUND: (" not in src else [
    int(v) / 100 for v in re.search(r"OPEN_GROUND: \([^)]*\) = \(([-\d, ]+)\)", src).group(1).split(",")]
d.rectangle([P((x0, z1)), P((x1, z0))], outline=(200, 170, 40), width=2)
for x, z, r in table("OPEN_CIRCLES"):
    disc((x, z), r, outline=(200, 170, 40), width=2)
for name in ("FALL_HOLE", "NEW_HOLE"):
    d.polygon([P(p) for p in table(name)], fill=(20, 24, 40))
line(table("TRAIL"), (120, 78, 44), 12)
line(table("RUN"), (225, 100, 30), 9)
line(table("BODY"), (130, 20, 45), 9)
tail = (-111, 297)
disc(tail, 40, outline=(225, 100, 30), width=3)
for c in table("CROSSINGS"):
    disc(c, 8, outline=(255, 255, 255), width=2)
for name, p in (("camp", (-52, 592)), ("climb-out", (-24, 574)), ("wreck", (-34, 34))):
    disc(p, 5, fill=(240, 190, 40), outline=(60, 40, 0))
    text((p[0] + 10, p[1]), name, 13)
text((-95, 320), "the tail comes up")
text((150, 420), "torn trail")
text((-270, 130), "cart's drag, 324 m")
text((-330, -60), "the body's line")
text((520, 300), "east saddle: trail in, road out")
text((-420, 990), "the river, in by the north-west notch")
text((-745, 1140), "The bowl over the pit. +z is up, +x right. White rings: crossings. Yellow: the animals' ground.", 18)
im.save(os.path.join(here, "plan.png"), optimize=True)
