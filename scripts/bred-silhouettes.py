"""Draw one sheet a place of every kept kind's SIDE SILHOUETTE, small, in a grid.

    cargo build --release -p sim --bin breedcheck
    mkdir -p target/contact
    ./target/release/breedcheck bred underfall > target/contact/bred_underfall.txt
    ./target/release/breedcheck bred wood      > target/contact/bred_wood.txt
    python3 -I scripts/bred-silhouettes.py target/contact docs/world/creatures/generator/sheets [prefix]

Writes `<prefix>silhouettes_underfall.png` and `<prefix>silhouettes_wood.png` (the prefix is
empty, or `before_` for the table a round started from): every creature of the baked table
(`sim::breed::bred::TABLE`, the hand-written stand-ins left out) as its built boxes at rest,
looked at from the side, nose to the right, standing on a line, each scaled to fill its cell
(the search's own `shape::Silhouette` is scale-free too, so the outline is what is compared,
not the size). Flat ink, so the eye reads outline and nothing else: grey for the body and its
legs, red for the head, **teal for the plates the vocabulary round added (a sail, a frill)**.
A row's number and cell are under it, with a letter for each new gene it carries (N a long neck,
L a lean, S a sail, F a frill).

It reads the same `breedcheck -- bred` dump `scripts/bred-sheet.py` does and reuses
`scripts/breed-sheet.py`'s parse and hull. What it cannot show: the front view (the second half
of the search's silhouette), colour, skin, pose."""
import importlib.util
import os
import sys

sys.dont_write_bytecode = True

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
_args = sys.argv[1:]
spec = importlib.util.spec_from_file_location("bs", os.path.join(HERE, "breed-sheet.py"))
bs = importlib.util.module_from_spec(spec)
sys.argv = sys.argv[:1]
spec.loader.exec_module(bs)

CELL_W, CELL_H = 210, 150
ART_H = 112
COLS = 8
INK = (58, 62, 74)
HEAD = (196, 82, 62)
PLATE = (0, 142, 152)
PAPER = (250, 249, 245)


def read_dump(path):
    """Blocks of a `creature` line, a `gen` line and `obox` lines each."""
    blocks, cur = [], None
    for line in open(path):
        if line.startswith("creature "):
            cur = [line]
            blocks.append(cur)
        elif cur is not None:
            cur.append(line)
    out = []
    for b in blocks:
        left, name, scores, desc, size = [x.strip() for x in b[0].rstrip("\n").split("|")]
        _, place, idx, cell = left.split()
        gen = bs.parse_lines("".join(b[1:])) if hasattr(bs, "parse_lines") else parse_text("".join(b[1:]))
        out.append({"idx": int(idx), "cell": cell, "name": name, "desc": desc, "gen": gen[0]})
    return out


def parse_text(text):
    import tempfile

    with tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False) as f:
        f.write(text)
        path = f.name
    try:
        return bs.parse(path)
    finally:
        os.unlink(path)


def badges(desc):
    out = ""
    if "long neck" in desc:
        out += "N"
    if "front high" in desc or "rear high" in desc:
        out += "L"
    if "sail" in desc:
        out += "S"
    if "frill" in desc:
        out += "F"
    return out


def side(gen):
    """Each box as the hull of its corners seen from the side (x along, y up)."""
    polys = []
    for (tag, name, *_), cs in zip(gen["boxes"], gen["corners"]):
        pts = [(round(x, 4), round(y, 4)) for (x, y, _z) in cs]
        poly = bs.hull(pts)
        if len(poly) < 3:
            continue
        colour = PLATE if name in ("sail", "frill") else HEAD if tag == "head" else INK
        order = 2 if name in ("sail", "frill") else 1 if tag == "head" else 0
        polys.append((order, colour, poly))
    return sorted(polys, key=lambda p: p[0])


def draw_cell(c):
    im = Image.new("RGB", (CELL_W, CELL_H), PAPER)
    d = ImageDraw.Draw(im)
    polys = side(c["gen"])
    xs = [p[0] for _, _, poly in polys for p in poly]
    ys = [p[1] for _, _, poly in polys for p in poly]
    lo_x, hi_x, lo_y, hi_y = min(xs), max(xs), min(ys), max(ys)
    w, h = max(hi_x - lo_x, 0.05), max(hi_y - lo_y, 0.05)
    scale = min((CELL_W - 20) / w, (ART_H - 14) / h)
    ox = (CELL_W - w * scale) / 2 - lo_x * scale
    base = 6 + ART_H - 8
    d.line([6, base, CELL_W - 6, base], fill=(205, 200, 188), width=1)
    for _, colour, poly in polys:
        d.polygon([(ox + x * scale, base - (y - lo_y) * scale) for x, y in poly], fill=colour)
    tag = badges(c["desc"])
    d.text((6, CELL_H - 30), f"{c['idx']:02d}  {c['cell']}", fill=(40, 40, 40), font=bs.SMALL)
    if tag:
        d.text((6, CELL_H - 16), tag, fill=PLATE, font=bs.BOLD)
    return im


def sheet(place, cells, out, title):
    rows = (len(cells) + COLS - 1) // COLS
    legend = 52
    im = Image.new("RGB", (COLS * CELL_W, legend + rows * CELL_H), PAPER)
    d = ImageDraw.Draw(im)
    d.text((10, 8), f"{place}: {title}, side silhouettes of the {len(cells)} kept kinds", fill=(20, 20, 20), font=bs.BOLD)
    x = 10
    for colour, word in ((INK, "body, legs, tail"), (HEAD, "head"), (PLATE, "sail or frill")):
        d.rectangle([x, 32, x + 14, 44], fill=colour)
        d.text((x + 20, 31), word, fill=(60, 60, 60), font=bs.SMALL)
        x += 150
    d.text((x, 31), "N long neck   L lean   S sail   F frill   (each scaled to its cell, nose right)", fill=(110, 110, 110), font=bs.SMALL)
    for i, c in enumerate(cells):
        t = draw_cell(c)
        px, py = (i % COLS) * CELL_W, legend + (i // COLS) * CELL_H
        im.paste(t, (px, py))
        d.rectangle([px, py, px + CELL_W - 1, py + CELL_H - 1], outline=(224, 220, 210))
    im.save(out)
    print(out, im.size)


def main():
    src = _args[0] if _args else "target/contact"
    dst = _args[1] if len(_args) > 1 else "docs/world/creatures/generator/sheets"
    prefix = _args[2] if len(_args) > 2 else ""
    os.makedirs(dst, exist_ok=True)
    for key, place in (("underfall", "Underfall"), ("wood", "Great Wood")):
        cells = [c for c in read_dump(os.path.join(src, f"bred_{key}.txt")) if not c["name"]]
        title = "before the vocabulary round" if prefix else "after the vocabulary round"
        sheet(place, cells, os.path.join(dst, f"{prefix}silhouettes_{key}.png"), title)


if __name__ == "__main__":
    main()
