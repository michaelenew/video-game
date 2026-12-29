"""One sheet of side silhouettes at TRUE SCALE, with a 1.8 m person in every cell.

    cargo build --release -p sim --bin breedcheck
    mkdir -p target/contact
    ./target/release/breedcheck truescale table 5          > target/contact/ts_table.txt
    ./target/release/breedcheck truescale 11 3000 6 5      > target/contact/ts_f11.txt   # fresh seed, rounds, take, length m
    python3 -I scripts/bred-truescale.py out.png target/contact/ts_table.txt target/contact/ts_f11.txt ...

Every body is brought to one length by its SIZE SLIDER ALONE (`breedcheck truescale`),
nothing hand-set, and drawn at the same pixels a metre, so what shows is what the
generator makes at the size of a first quarry. The person is a grey 1.8 m figure to
the left of each body. Plain duplicates (the same description) are dropped; nothing
else is. Numbers: U<row> for a baked Underfall kind, F<seed>.<n> for a fresh one.
Reuses `scripts/bred-silhouettes.py`'s parse and outline (red head, teal plates)."""
import importlib.util
import os
import sys

sys.dont_write_bytecode = True
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
args = sys.argv[1:]
spec = importlib.util.spec_from_file_location("sil", os.path.join(HERE, "bred-silhouettes.py"))
sil = importlib.util.module_from_spec(spec)
sys.argv = sys.argv[:1]
spec.loader.exec_module(sil)

PX = 46  # pixels a metre
COLS = 5
PERSON = (120, 140, 170)


def label(c):
    if c["cell"] and c.get("place", "").startswith("fresh"):
        return f"F{c['place'][5:]}.{c['idx']}"
    return f"U{c['idx']:02d}"


def main():
    out, files = args[0], args[1:]
    cells, seen = [], set()
    for path in files:
        for line_block in sil.read_dump(path):
            c = line_block
            # `read_dump` does not keep the place; recover it from the file name.
            c["place"] = "fresh" + os.path.basename(path).split("_f")[-1].split(".")[0] if "_f" in os.path.basename(path) else "underfall"
            if c["desc"] in seen:
                continue
            seen.add(c["desc"])
            cells.append(c)
    shapes = []
    for c in cells:
        polys = sil.side(c["gen"])
        xs = [p[0] for _, _, poly in polys for p in poly]
        ys = [p[1] for _, _, poly in polys for p in poly]
        shapes.append((polys, min(xs), max(xs), min(ys), max(ys)))
    w_m = max(s[2] - s[1] for s in shapes) + 1.4
    h_m = max(s[4] - s[3] for s in shapes) + 0.5
    cw, ch = int(w_m * PX), int(h_m * PX) + 34
    rows = (len(cells) + COLS - 1) // COLS
    im = Image.new("RGB", (COLS * cw, 40 + rows * ch), sil.PAPER)
    d = ImageDraw.Draw(im)
    d.text((10, 10), f"{len(cells)} bodies, side-on, nose right, ONE SCALE ({PX} px a metre), each brought to 5 m by its size slider only; grey figure 1.8 m", fill=(20, 20, 20), font=sil.bs.BOLD)
    for i, (c, (polys, lx, hx, ly, hy)) in enumerate(zip(cells, shapes)):
        px, py = (i % COLS) * cw, 40 + (i // COLS) * ch
        base = py + ch - 30
        d.rectangle([px, py, px + cw - 1, py + ch - 1], outline=(224, 220, 210))
        d.line([px + 4, base, px + cw - 4, base], fill=(205, 200, 188))
        ox = px + 0.9 * PX - lx * PX
        for _, colour, poly in polys:
            d.polygon([(ox + x * PX, base - (y - ly) * PX) for x, y in poly], fill=colour)
        # the person, 1.8 m, on the same line
        pxx = px + 0.45 * PX
        d.rectangle([pxx - 0.2 * PX, base - 1.5 * PX, pxx + 0.2 * PX, base - 0.8 * PX], fill=PERSON)
        d.rectangle([pxx - 0.15 * PX, base - 0.8 * PX, pxx + 0.15 * PX, base], fill=PERSON)
        d.ellipse([pxx - 0.13 * PX, base - 1.8 * PX, pxx + 0.13 * PX, base - 1.52 * PX], fill=PERSON)
        d.text((px + 6, base + 4), f"{label(c)}  {c['cell']}", fill=(40, 40, 40), font=sil.bs.SMALL)
        d.text((px + 6, base + 17), c["desc"][:64], fill=(110, 110, 110), font=sil.bs.SMALL)
    im.save(out)
    print(out, im.size, len(cells))


main()
