"""Draw the generator's contact sheets from `breedcheck -- bred` dumps.

    cargo build --release -p sim --bin breedcheck
    mkdir -p target/contact
    ./target/release/breedcheck bred underfall > target/contact/bred_underfall.txt
    ./target/release/breedcheck bred wood      > target/contact/bred_wood.txt
    python3 scripts/bred-sheet.py target/contact docs/world/creatures/generator/sheets

One PNG per place, or two when a place keeps more than `PER_SHEET` (round 4: about forty a
place, five rows of four to a sheet stays legible at full size): `sheet_<place>.png`, or
`sheet_<place>_1.png` and `sheet_<place>_2.png`. Every creature of the baked table
(`sim::breed::bred::TABLE`) as its builder boxes at rest, isometric on a
gridded ground, labelled with its cell, its score and the one-line
description generated from its genes. It reuses `scripts/breed-sheet.py`'s
parse and box drawing, so the picture is the one the lineage sheets draw.

What it cannot show (the faults, listed under every sheet in
`docs/world/creatures/generator/first-proof.md`): boxes at rest, not the
game's grown skin; no colour but the part's tag; an isometric view, not the
fighter's camera; a swarm as the one body it is drawn from; no pose."""
import importlib.util
import os
import sys

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
_args = sys.argv[1:]
spec = importlib.util.spec_from_file_location("bs", os.path.join(HERE, "breed-sheet.py"))
bs = importlib.util.module_from_spec(spec)
sys.argv = sys.argv[:1]
spec.loader.exec_module(bs)

CELL_W, CELL_H = 380, 360
ART_H = 230
COLS = 4
PER_SHEET = 20


def read_dump(path):
    """Blocks of `creature` + `gen` + `obox` lines, one per creature."""
    blocks, cur = [], None
    for line in open(path):
        if line.startswith("creature "):
            cur = [line]
            blocks.append(cur)
        elif cur is not None:
            cur.append(line)
    out = []
    for b in blocks:
        head = b[0].rstrip("\n")
        left, name, scores, desc, size = [x.strip() for x in head.split("|")]
        _, place, idx, cell = left.split()
        tmp = "".join(b[1:])
        gens = parse_text(tmp)
        out.append({
            "place": place.replace("_", " "), "idx": int(idx), "cell": cell,
            "name": name, "scores": scores, "desc": desc,
            "length": size.split()[0], "top": size.split()[1], "gen": gens[0],
        })
    return out


def parse_text(text):
    import tempfile
    with tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False) as f:
        f.write(text)
        name = f.name
    try:
        return bs.parse(name)
    finally:
        os.unlink(name)


def wrap(draw, text, font, width):
    lines, line = [], ""
    for word in text.replace(", ", ",\u0001").split("\u0001"):
        trial = (line + " " + word).strip() if line else word
        if draw.textlength(trial, font=font) <= width:
            line = trial
        else:
            lines.append(line)
            line = word
    if line:
        lines.append(line)
    return lines


def draw_cell(c):
    g = c["gen"]
    im = Image.new("RGB", (CELL_W, CELL_H), bs.BG)
    d = ImageDraw.Draw(im)
    stand_in = bool(c["name"])
    d.rectangle([1, 1, CELL_W - 2, CELL_H - 2], outline=(220, 140, 60) if stand_in else (214, 210, 200), width=2 if stand_in else 1)
    d.text((8, 4), (c["name"] + ": " if stand_in else "") + c["cell"].replace("/", " / "), fill=(30, 30, 30), font=bs.BOLD if not stand_in else bs.FONT)
    d.text((8, 24), c["scores"].replace("plausible", "plaus"), fill=(90, 90, 90), font=bs.SMALL)
    allc = [p for cs in g["corners"] for p in cs]
    xs = [p[0] for p in allc]
    zs = [p[2] for p in allc]
    ys = [p[1] for p in allc]
    pts = [bs.iso(x, y, z) for (x, y, z) in allc] + [bs.iso(x, 0, z) for (x, _, z) in allc]
    w = max(p[0] for p in pts) - min(p[0] for p in pts)
    h = max(p[1] for p in pts) - min(p[1] for p in pts)
    scale = min((CELL_W - 40) / max(w, 0.2), (ART_H - 30) / max(h, 0.2))
    cx, cz = (min(xs) + max(xs)) / 2, (min(zs) + max(zs)) / 2
    mx, my = bs.iso(cx, max(ys) / 2, cz)
    tile = Image.new("RGB", (CELL_W - 6, ART_H), bs.BG)
    td = ImageDraw.Draw(tile)
    origin = (tile.width / 2 - mx * scale, ART_H / 2 - my * scale + 6)
    step = 5.0 if max(max(xs) - min(xs), max(zs) - min(zs)) > 12 else 1.0
    extent = max(max(xs) - min(xs), max(zs) - min(zs)) * 0.9 + 2
    gx = origin[0] - bs.iso(cx, 0, cz)[0] * scale + bs.iso(0, 0, 0)[0]
    gy = origin[1] - bs.iso(cx, 0, cz)[1] * scale
    bs.draw_ground(td, (gx, gy), scale, extent, step)
    for cs in g["corners"]:
        foot = [bs.iso(x, 0, z) for (x, _, z) in cs]
        poly = bs.hull([(round(px, 4), round(py, 4)) for px, py in foot])
        if len(poly) >= 3:
            td.polygon([(origin[0] + px * scale, origin[1] + py * scale) for px, py in poly], fill=(205, 200, 184))
    for b in sorted(g["boxes"], key=lambda b: (b[2] + b[4] + b[3] * 0.5)):
        bs.draw_obox(td, b, bs.COL.get(b[0], (100, 100, 100)), origin, scale)
    im.paste(tile, (3, 44))
    # A bar of a round length that fits, and the length.
    bar = max(l for l in (0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0) if l * scale <= 110 or l == 0.1)
    bx, by = 10, 44 + ART_H - 22
    d.line([bx, by, bx + scale * bar, by], fill=(60, 60, 60), width=3)
    d.text((bx + scale * bar + 6, by - 7), f"{bar:g} m   grid {step:g} m", fill=(110, 110, 110), font=bs.SMALL)
    d.text((bx, by + 6), f"body {c['length']} m long, {c['top']} m high", fill=(110, 110, 110), font=bs.SMALL)
    y = 44 + ART_H + 4
    for line in wrap(d, c["desc"], bs.SMALL, CELL_W - 16)[:5]:
        d.text((8, y), line, fill=(40, 60, 100), font=bs.SMALL)
        y += 14
    return im


def sheet(place, cells, out, part=""):
    rows = (len(cells) + COLS - 1) // COLS
    legend = 56
    im = Image.new("RGB", (COLS * CELL_W, legend + rows * CELL_H), bs.BG)
    d = ImageDraw.Draw(im)
    d.text((10, 8), f"{place}{part}: the generator's table (and stand-ins, orange)", fill=(20, 20, 20), font=bs.BOLD)
    x = 10
    for tag, col in bs.COL.items():
        d.rectangle([x, 32, x + 14, 46], fill=col)
        d.text((x + 18, 32), tag, fill=(60, 60, 60), font=bs.SMALL)
        x += 82
    d.text((x + 10, 32), "builder boxes at rest, isometric, no colour, no skin", fill=(150, 60, 60), font=bs.SMALL)
    for i, c in enumerate(cells):
        im.paste(draw_cell(c), ((i % COLS) * CELL_W, legend + (i // COLS) * CELL_H))
    im.save(out)
    print(out, im.size)


def main():
    src = _args[0] if _args else "target/contact"
    dst = _args[1] if len(_args) > 1 else "docs/world/creatures/generator/sheets"
    os.makedirs(dst, exist_ok=True)
    for key, place in (("underfall", "Underfall"), ("wood", "Great Wood")):
        cells = read_dump(os.path.join(src, f"bred_{key}.txt"))
        for old in ("", "_1", "_2"):
            try:
                os.unlink(os.path.join(dst, f"sheet_{key}{old}.png"))
            except FileNotFoundError:
                pass
        if len(cells) <= PER_SHEET:
            sheet(place, cells, os.path.join(dst, f"sheet_{key}.png"))
            continue
        half = (len(cells) + 1) // 2
        bred = [c for c in cells if not c["name"]]
        last = bred[-1]["idx"]
        sheet(place, cells[:half], os.path.join(dst, f"sheet_{key}_1.png"), f" (1 of 2, rows {cells[0]['idx']}-{cells[half - 1]['idx']})")
        more = " and the stand-ins" if len(bred) < len(cells) else ""
        sheet(place, cells[half:], os.path.join(dst, f"sheet_{key}_2.png"), f" (2 of 2, rows {cells[half]['idx']}-{last}{more})")


if __name__ == "__main__":
    main()
