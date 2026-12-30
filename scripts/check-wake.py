#!/usr/bin/env python3
"""Check the filmed Underfall wake before the lure surfaces. Requires Pillow."""
import argparse
import os
from pathlib import Path
import subprocess

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parents[1]
TAPE = ROOT / "docs/world/playtests/ambush-34.replay"
EYE = "-146.06 229.74 247.85 -113.97 191.66 279.94\n"


def capture(game, out):
    out.mkdir(parents=True)  # Never mix frames from two runs.
    track = out / "fixed.track"
    track.write_text(EYE * 766)
    env = {k: v for k, v in os.environ.items() if not k.startswith("SHOT_")}
    env.update(DEMO="0", ARENA_CHECKOUT=str(ROOT),
               CARGO_MANIFEST_DIR=str(ROOT / "crates/game"),
               BEVY_ASSET_ROOT=str(ROOT / "crates/game"), SHOT_WIDTH="800",
               SHOT_BARE="1", SHOT_TRACK=str(track), SHOT_REC="4,80,4",
               SHOT_OUT=str(out / "f"))
    subprocess.run([game.resolve(), "--replay", TAPE], cwd=ROOT, env=env, check=True)


def check(folder):
    def read(tick):
        with Image.open(folder / f"f_{tick:05}.png") as frame:
            if frame.size != (800, 450):
                raise SystemExit("Expected 800 × 450 fixed overhead frames")
            return frame.convert("RGB")

    first = read(4)
    counts = []
    for tick in (20, 40, 60, 80):
        delta = ImageChops.difference(first, read(tick))

        def changed(box):
            red, green, blue = delta.crop(box).split()
            largest = ImageChops.lighter(ImageChops.lighter(red, green), blue)
            return sum(largest.histogram()[33:])

        whole = changed((345, 130, 540, 252))
        near = changed((421, 182, 449, 207))
        far = changed((387, 199, 410, 228))
        quiet = changed((320, 100, 361, 149))
        print(f"{tick}: wake={whole} road={near} lure={far} control={quiet}")
        counts.append((near, far, quiet))

    # Require growth downfield. A static mesh, local flicker or camera
    # movement should not pass just because many pixels are different.
    return (counts[0][0] > 100 and counts[0][1] < 40 and counts[-1][1] > 150
            and max(row[2] for row in counts) < 40)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("frames", type=Path, help="folder with raw f_00004.png etc.")
    parser.add_argument("--render", type=Path, metavar="GAME",
                        help="capture into a new folder using this native binary")
    args = parser.parse_args()
    if args.render:
        capture(args.render, args.frames.resolve())
    if not check(args.frames):
        raise SystemExit("No advancing wake detected. Check the camera and raw frames.")
