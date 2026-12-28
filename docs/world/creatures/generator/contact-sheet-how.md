# A contact sheet of bred creatures: the cheapest honest route

**STANDING RULE (the owner, 2026-12-27): no animal is proposed, ranked or judged, by anyone, from anything but its GROWN SKIN. The box sheets in this document and `scripts/bred-sheet.py`, `scripts/bred-silhouettes.py` and `scripts/bred-truescale.py` are for debugging bodies only, never for judging them. To see an animal as a player does, use `./scripts/stand-line-up.sh` (section 6): it grows the body and stands it in daylight.**

Research note, read-only, 2026-12-17. Question: how to draw about a dozen
creatures bred from `crates/sim/src/breed/` as a labelled grid, on a headless
Linux box (Xvfb, lavapipe), where one game launch to a screenshot takes minutes.

## 1. Answer

Use the **sim-only box dump plus PIL** route that `scripts/breed-sheet.py` already
uses for the lineage sheets. It needs no GPU, no Bevy, no Blender, and it runs in
milliseconds per creature. It shows the creature builder's **boxes**, not the
game's grown skin, so it answers "what body did the genome make and does it
stand up", not "how does it look".

## 2. Existing tools, by route

| Route | What it draws | Cost here | Bred bodies? |
| --- | --- | --- | --- |
| `cargo run -p sim --bin breedcheck -- boxes ...` + `scripts/breed-sheet.py` | every generation's body as isometric side-view boxes, labelled with stance, plausibility, tier and the description | measured: `boxes` runs in ~3 ms (release binary already in `target/release/`); PIL sheet is seconds | **yes** |
| `breedcheck -- film` / `strides` + `scripts/breed-motion.py` | every move as frames with its hit spheres; gaits as footfall cycles | same binary; PIL | yes |
| `GROWN_LINES=1 cargo test -p game --bin game grown_lines` + `art/blender.sh art/lineage.py` | the game's own **grown** mesh, coloured, per stage | cargo test compiles the whole `game` crate (Bevy); Blender needs `./scripts/setup-tools.sh art`, which is **not installed** here (`target/art` absent) | yes, but only the lines in `game::bred::lines` (hand-picked), not arbitrary genomes |
| `cargo run -p eye --example shot -- --hunt <species>` | a CPU picture from a fighter's camera | ~1 s | **no**: `eye` draws species tables; `crates/eye/src/raster.rs` is a private module |
| `cargo run -p look --example skies` / `sheet` | sky contact sheet, PPM via `look::sheet::write` | ~1 s | not creatures |
| `cargo run -p sound --example sheet` | sound spectrogram sheet | n/a | not creatures |
| game launch with `SHOT_BEAST`, `SHOT_PORTRAIT`, `SHOT_FORM`, `SHOT_SPIN` | one fighter/creature per launch, from the game's camera | minutes each (Xvfb + lavapipe, `./scripts/screenshot.sh`) | **no**: a genome is not in the world (see `vocabulary-today.md` §0); the game fights only hand-written `species::Monster` tables |

Hooks in `crates/game/src/main.rs` (all screenshot-only, none gallery):
- `SHOT_BEAST=angle,distance,height` (line ~9448): camera round `sim.cur.monsters[0]`, the first creature in the fight.
- `SHOT_PORTRAIT=seat,angle,distance,height` (line ~9463): camera round one fighter. `SHOT_SPIN=deg/s` turns it (a turntable).
- `SHOT_FORM=<weapon>,<n>` (line ~1895): a Champion's liquid form. Not relevant to creatures.
- `SHOT_FRAME`, `DEMO=0`, `SHOT_PITCH`, `SHOT_YAW`, `SHOT_BARE`: framing and timing for any of the above.

None of these takes a list. A game launch draws one creature (or one fighter) per process.

How the existing bred pictures were made:
- **0032** (growing crossbreeds): `GROWN_LINES=1 ... grown_lines`, then `art/blender.sh art/lineage.py`. Lines are strips of stages, rendered by Blender.
- **0033** (hand-edited crossbreeds): the same test writes `_raw.obj` (breeder's body) beside `.obj` (with `game::touch` edits).
- **0035** (bred as the game breeds): the body-and-moves checks; `FAMILY_FROM=2000 FAMILIES=500 cargo test -p sim --test strides bred_bodies`. It is a test, not a picture.
- The shipped sheets in `docs/design/gallery/breed/` (`lineages_high.png` and friends) were made by `breedcheck -- boxes` into `scripts/breed-sheet.py`, per its docstring.

## 3. Recommended route for a dozen creatures

Each creature is one `boxes` dump: a genome from an archetype, mutated `N`
generations with the seed. The last generation is the creature. Twelve seeds,
twelve bodies, one grid.

```
cd /home/user/video-game
cargo build --release -p sim --bin breedcheck      # seconds if target/release is current
mkdir -p target/contact
for s in $(seq 1 12); do
  ./target/release/breedcheck boxes ridgeback none none 0 $s 30 > target/contact/c$s.txt
done
```

Then draw the grid. This imports `breed-sheet.py` the way `breed-motion.py` does, so
its `parse`, `draw_strip` and fonts are reused and nothing new is written to `scripts/`:

```
python3 -I - <<'EOF'
import importlib.util, sys, glob
from PIL import Image, ImageDraw
spec = importlib.util.spec_from_file_location("bs", "scripts/breed-sheet.py")
bs = importlib.util.module_from_spec(spec); sys.argv = sys.argv[:1]; spec.loader.exec_module(bs)
files = sorted(glob.glob("target/contact/c*.txt"), key=lambda p: int(p.split("/c")[-1][:-4]))
cells = [bs.draw_strip(p.split("/")[-1][:-4], [bs.parse(p)[-1]], 300, 300) for p in files]
cols = 4; rows = (len(cells) + cols - 1) // cols
W, H = cols * cells[0].width, rows * cells[0].height
sheet = Image.new("RGB", (W, H), bs.BG)
for i, c in enumerate(cells):
    sheet.paste(c, ((i % cols) * c.width, (i // cols) * c.height))
sheet.save("target/contact/sheet.png"); print("target/contact/sheet.png", sheet.size)
EOF
```

Check `draw_strip`'s label before trusting it (`sed -n 244,304p scripts/breed-sheet.py`);
if it labels only the lineage name, add the tier and seed with `ImageDraw` on each cell.
Output: `target/contact/sheet.png` (a dozen cells, about 1200x900). Estimate: under a
minute end to end once the release binary is built.

Other ways to pick the twelve: a different archetype (`ridgeback`, `galewing`, `mantis`)
as the first argument, a donor and trophy (`boxes ridgeback mantis feather 1 7 30`),
or `-- drift <seed>` for printed text rather than boxes.

## 4. Faults: what this will not show

- **Not the game's body.** It draws `breed::build::body` boxes at rest, not the grown mesh (`game::grown`), which is what the player sees. Shapes that the grown skin fills or trims will look different.
- **No colour, skin, eyes, or look.** Parts are coloured by tag (torso, head, limb, wing, tail), not by the game's palette.
- **No pose beyond rest.** Add `phase` (seventh argument) and `fly` (eighth) to `boxes` for a stride or flight pose.
- **Not a verdict on movement.** A creature can look right and still fail `verdict`/`moves`; read the tier and verdict on the gen line.
- **Isometric, not a camera.** The eye-level and the fighter's view (what a player judges) need the game.
- **Random creatures.** Seeds 1–12 are arbitrary; a sheet of "good" ones needs `plan::assess` tier filtering first.

## 5. If the game's own picture is needed

Only for a lineage in `game::bred::lines`: `GROWN_LINES=1 cargo test -p game --bin game grown_lines`
then `art/blender.sh art/lineage.py --line <name> --stages 0,3,6`, after
`./scripts/setup-tools.sh art`. For an arbitrary genome there is no path without code: the genome is not in the world,
and `eye` and the game read species tables. A new route would need `game::bred` to
take a genome as a species, or a `look` example that rasterises `breed::build::body`
parts (the same job `crates/eye/src/raster.rs` does, made public).

## 6. The game's own picture of any body (2026-12-27)

`./scripts/stand-line-up.sh out.jpg U12 U26 11:3 F22.1` stands each named body on the South Bank's meadow in
daylight, side-on with a fighter beside it, and tiles the game's pictures into one numbered sheet. A body is a baked
Underfall row (`U12` or `12`) or a fresh one from `breedcheck truescale picks` (`11:3` or `F11.3`: seeds 11, 22 and 33,
index 0 to 5; `crates/sim/src/breed/stand.rs`, a table of 18 fresh genomes written by that command). `LEN=5` brings
each to that many metres by its size slider alone (`LEN=0` leaves it its own); the default is five, the length
the true-scale box sheet (`scripts/bred-truescale.py`) uses, so the two compare.

How it works: `SHOT_STAND`, `SHOT_STAND1..3` and `SHOT_STAND_LEN` (`crates/game/src/shot.rs`) set the Oven knobs
`BredStand`, `BredStand1..3` and `BredStandLength` before the world is built; `genome_of` then returns that body for
the first hunt's quarry (and its three small ones), so it uses **their slots** underneath, one body a start (about
fifty seconds). The body is drawn by the renderer's painted boxes (`game::wild`, its own skin per kind, a coat made
from its own genome by `look::brood::coat_of_genome`), **not** the grown skin: that exists only for the baked
kinds in `bredskin::BAKED` (3, 4, 7, 17, 24, 25, 26, 29, 31), and only when the body is that kind itself. It is awake,
so it may have turned or stepped by the time the picture is taken.
