"""Check the 800×450 guard view. See docs/context/places/underfall-exchange.md."""
from pathlib import Path
from sys import argv
import numpy as np
from PIL import Image
from scipy.ndimage import label, find_objects

if len(argv) != 2:
    raise SystemExit("usage: python3 scripts/check-crossing-glints.py SHOT_DIRECTORY")

widest = tallest = lit = 0
for frame in range(4212, 4228, 3):
    im = Image.open(Path(argv[1]) / f'f_{frame:05d}.png')
    assert im.size == (800, 450)
    # Open water at frame left, away from the reticle, the title and the shore.
    rgb = np.asarray(im.convert('RGB'))[199:248, 0:230]
    glints, _ = label(rgb.min(axis=2) > 130)
    for y, x in find_objects(glints):
        widest = max(widest, x.stop - x.start)
        tallest = max(tallest, y.stop - y.start)
    lit += np.count_nonzero(glints)
print(f'Widest {widest}px, tallest {tallest}px, {lit} lit pixels over 6 frames')
# Allow a close pair, but no large white discs or missing reflections.
assert lit >= 12 and widest <= 40 and tallest <= 7
