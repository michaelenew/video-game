"""Draw one magic sheet a place: every magical kind of the Underfall and of the Great Wood.

    cargo build --release -p sim --bin breedcheck
    mkdir -p target/contact
    ./target/release/breedcheck bred underfall > target/contact/bred_underfall.txt
    ./target/release/breedcheck bred wood      > target/contact/bred_wood.txt
    python3 -I scripts/magic-places.py target/contact docs/world/creatures/magic

Writes `<outdir>/sheet_underfall.png` and `<outdir>/sheet_wood.png`
(docs/world/creatures/magic/design.md sections 3a and 10): the kinds of the baked table
(`sim::breed::bred::TABLE`) that have a school, each as its built body in side view, nose to
the right, with the indicator parts the genes chose (`look.<school>.<look>`, the real parts of
the body, not a schematic) drawn in their school's colour, grouped by school: the place's own
first, then its neighbours, then the rare ones. The place's dominant, neighbour and rare shares
are printed at the top, counted off the table, beside what the Oven's knobs ask for.

It reads the same `breedcheck -- bred` dump `scripts/bred-silhouettes.py` does (its parse and
its hull are reused), plus the `magic` line that dump prints for each place. What it cannot show:
the front view, the colour the game will give each school (the palette is the Look lead's to
settle, design section 6), motion, or an attack's ground mark (none is built yet)."""
import importlib.util
import os
import re
import sys

sys.dont_write_bytecode = True

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
_args = sys.argv[1:]
spec = importlib.util.spec_from_file_location("bsil", os.path.join(HERE, "bred-silhouettes.py"))
bsil = importlib.util.module_from_spec(spec)
sys.argv = sys.argv[:1]
spec.loader.exec_module(bsil)
bs = bsil.bs

PAPER = (250, 249, 245)
BODY = (176, 178, 186)
HEAD = (150, 152, 162)
EDGE = (88, 90, 100)

# The school colours: a starting set, as the first sheet's (the Look lead settles the palette).
COLOUR = {
    "stone": ((150, 104, 62), (74, 48, 24)),
    "fire": ((246, 110, 22), (120, 40, 0)),
    "air": ((120, 196, 244), (30, 84, 140)),
    "light": ((255, 226, 96), (176, 128, 0)),
    "dark": ((96, 40, 160), (36, 10, 70)),
    "blood": ((196, 16, 48), (90, 0, 16)),
    "shadow": ((36, 36, 48), (150, 150, 170)),
    "shape": ((226, 160, 30), (112, 70, 0)),
}
ORDER = ["stone", "fire", "air", "light", "dark", "blood", "shadow", "shape"]

CELL_W, CELL_H = 232, 168
ART_H = 112
COLS = 5


def read_places(path):
    """The `magic` line of a dump: dominant, neighbour, rare and forbidden schools."""
    out = {"dominant": "", "neighbour": [], "rare": [], "forbidden": []}
    for line in open(path):
        if line.startswith("magic "):
            for part in line.split("|")[1:]:
                key, *rest = part.split()
                v = rest[0].split(",") if rest else []
                out[key] = v[0] if key == "dominant" and v else ("" if key == "dominant" else v)
    return out


def schools_of(c):
    """The primary school, the accent, and every indicator part's name, of a kind."""
    desc = c["desc"]
    m = re.search(r"(\w+) magic", desc)
    primary = m.group(1) if m else ""
    a = re.search(r"with a touch of (\w+)", desc)
    looks = [name for (_tag, name, *_rest) in c["gen"]["boxes"] if name.startswith("look.")]
    return primary, (a.group(1) if a else ""), looks


def side(gen):
    """Each box as the hull of its corners seen from the side: grey for the body, and the
    indicators last, each in the colour of its school."""
    polys = []
    for (tag, name, *_), cs in zip(gen["boxes"], gen["corners"]):
        pts = [(round(x, 4), round(y, 4)) for (x, y, _z) in cs]
        poly = bs.hull(pts)
        if len(poly) < 3:
            continue
        if name.startswith("look."):
            school = name.split(".")[1]
            fill, edge = COLOUR.get(school, ((255, 0, 255), (0, 0, 0)))
            polys.append((2, fill, edge, poly))
        else:
            polys.append((1 if tag == "head" else 0, HEAD if tag == "head" else BODY, EDGE, poly))
    return sorted(polys, key=lambda p: p[0])


def pretty(name):
    return name.split(".", 2)[2].replace("_", " ")


def draw_cell(c, primary, accent, looks):
    im = Image.new("RGB", (CELL_W, CELL_H), PAPER)
    d = ImageDraw.Draw(im)
    polys = side(c["gen"])
    xs = [p[0] for *_, poly in polys for p in poly]
    ys = [p[1] for *_, poly in polys for p in poly]
    lo_x, hi_x, lo_y, hi_y = min(xs), max(xs), min(ys), max(ys)
    w, h = max(hi_x - lo_x, 0.05), max(hi_y - lo_y, 0.05)
    scale = min((CELL_W - 24) / w, (ART_H - 14) / h)
    ox = (CELL_W - w * scale) / 2 - lo_x * scale
    base = 6 + ART_H - 8
    d.line([6, base, CELL_W - 6, base], fill=(205, 200, 188), width=1)
    for _, fill, edge, poly in polys:
        pts = [(ox + x * scale, base - (y - lo_y) * scale) for x, y in poly]
        d.polygon(pts, fill=fill, outline=edge)
    d.text((6, CELL_H - 50), f"{c['idx']:02d}  {c['cell']}", fill=(40, 40, 40), font=bs.SMALL)
    label = primary + (f" + {accent}" if accent else "")
    d.text((6, CELL_H - 36), label, fill=COLOUR.get(primary, ((0, 0, 0), 0))[0], font=bs.BOLD)
    d.text((6, CELL_H - 20), ", ".join(pretty(n) for n in looks), fill=(90, 90, 90), font=bs.SMALL)
    return im


def pct(n, of):
    return f"{100 * n / of:.0f}%" if of else "0%"


def sheet(place, key, cells, magic, out):
    rows = []
    for c in cells:
        primary, accent, looks = schools_of(c)
        if primary:
            rows.append((c, primary, accent, looks))
    total = len(cells)
    mag = len(rows)
    by = {s: [r for r in rows if r[1] == s] for s in ORDER}
    dom = magic["dominant"]
    nb = [s for s in magic["neighbour"] if s]
    rare = [s for s in magic["rare"] if s]
    n_dom = len(by.get(dom, []))
    n_nb = sum(len(by[s]) for s in nb)
    n_rare = mag - n_dom - n_nb
    groups = [("own", dom)] + [("neighbour", s) for s in nb] + [("rare", s) for s in rare]
    seen = {s for _, s in groups}
    groups += [("stray", s) for s in ORDER if s not in seen and by[s]]
    groups = [(k, s) for k, s in groups if by.get(s)]
    head = 92
    height = head
    for _, s in groups:
        height += 26 + ((len(by[s]) + COLS - 1) // COLS) * CELL_H
    im = Image.new("RGB", (COLS * CELL_W, height + 8), PAPER)
    d = ImageDraw.Draw(im)
    d.text((10, 8), f"{place}: {mag} magical kinds of {total}  ({pct(mag, total)}), drawn with the indicator parts the genes chose", fill=(20, 20, 20), font=bs.BOLD)
    d.text((10, 30), f"dominant  {dom}: {n_dom} of {mag} ({pct(n_dom, mag)})", fill=COLOUR[dom][0] if dom in COLOUR else (0, 0, 0), font=bs.BOLD)
    d.text((10, 48), f"neighbour {' + '.join(nb) or 'none'}: {n_nb} of {mag} ({pct(n_nb, mag)})", fill=(60, 60, 60), font=bs.BOLD)
    d.text((10, 66), f"rare      {' / '.join(rare) or 'none'}: {n_rare} of {mag} ({pct(n_rare, mag)})" + (f"      forbidden: {', '.join(magic['forbidden'])}" if magic["forbidden"] else ""), fill=(60, 60, 60), font=bs.BOLD)
    y = head
    for kin, s in groups:
        fill, edge = COLOUR[s]
        d.rectangle([0, y, COLS * CELL_W, y + 22], fill=(238, 236, 228))
        d.rectangle([8, y + 4, 22, y + 18], fill=fill, outline=edge)
        d.text((30, y + 5), f"{s.upper()}  -  {kin}  -  {len(by[s])} kind" + ("s" if len(by[s]) != 1 else ""), fill=(30, 30, 30), font=bs.BOLD)
        y += 26
        for i, (c, primary, accent, looks) in enumerate(by[s]):
            t = draw_cell(c, primary, accent, looks)
            px, py = (i % COLS) * CELL_W, y + (i // COLS) * CELL_H
            im.paste(t, (px, py))
            d.rectangle([px, py, px + CELL_W - 1, py + CELL_H - 1], outline=(224, 220, 210))
        y += ((len(by[s]) + COLS - 1) // COLS) * CELL_H
    im.save(out)
    print(out, im.size)


def main():
    src = _args[0] if _args else "target/contact"
    dst = _args[1] if len(_args) > 1 else "docs/world/creatures/magic"
    os.makedirs(dst, exist_ok=True)
    for key, place in (("underfall", "Underfall"), ("wood", "Great Wood")):
        path = os.path.join(src, f"bred_{key}.txt")
        cells = [c for c in bsil.read_dump(path) if not c["name"]]
        sheet(place, key, cells, read_places(path), os.path.join(dst, f"sheet_{key}.png"))


if __name__ == "__main__":
    main()
