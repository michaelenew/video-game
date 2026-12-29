"""The unclassed traveller. Run art/blender.sh art/recruit/build.py --size 1024."""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "lib"), os.path.join(HERE, "..", "champion")]

import character  # noqa: E402
import outfit  # noqa: E402,F401
from recipe import BODY, GIRTH, HEAD_SCALE  # noqa: E402,F401

NAME = "recruit"
# The reference build and its clips, already exported by anim.
CLASS = "Champion"
COLOURS = {
    "knit": (0.16, 0.10, 0.06),
    "knit/2": (0.36, 0.21, 0.12),
    "knit/3": (0.07, 0.04, 0.022),
    "knit/4": (0.025, 0.015, 0.01),
    "smock": (0.48, 0.39, 0.25),
    "trousers": (0.11, 0.055, 0.026),
    "boot": (0.046, 0.027, 0.016),
    "leather": (0.12, 0.058, 0.026),
    "hair": (0.038, 0.020, 0.010),
    "scalp": (0.019, 0.010, 0.005),
    "sash": (0.80, 0.80, 0.80),
    "eye": (0.70, 0.68, 0.66),
    "eye/2": (0.12, 0.16, 0.22),
    "eye/3": (0.01, 0.01, 0.015),
}
GLOW = (0.0, 0.0, 0.0)
METAL = {}
ART = {"shade_tint": (0.6, 0.6, 0.9), "trim": (1.6, 1.4, 1.0)}

character.build(sys.modules[__name__])
