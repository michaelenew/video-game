# A struck fighter shows what a struck creature shows

The owner, 2026-12-25: "Combat looks the same both ways. I forgot about the
standing rule. It doesn't apply to engine or aesthetics changes."

**One path.** Do not write a second one for fighters. Read
`crates/view/src/hits.rs` whole, `crates/view/src/hits/place.rs`,
`crates/game/src/hitfx.rs` whole, `crates/view/src/bars.rs` (what a slot is) and
`docs/world/look22/hits/README.md` first.

1. `view::hits`: fighters are bodies too. After the creatures' slots come one a
   seat: `FIGHTERS_AT = bars::SLOTS`, `BODIES = SLOTS + MAX_PLAYERS`. Give each
   present, played fighter the same description a creature has (key, health,
   box, crown) and run it through the very same loop in `frame`: the same rule
   for a blow (health lost), for a kill, for a rollback, for healing. `fought` and
   `fighters` go; the crosshair still warms only for a blow of the watched seat's
   own (a creature's health, or another fighter's), as its tests say. A respawn or
   a new round (health up again) must never read as a blow; nor must a change of
   class or of place.
2. **Who struck**: `striker` finds a fighter's move or something thrown. A blow
   on a fighter by a creature has no `By`: add who (`By` or a sibling: the
   monster, critter or bred slot nearest whose blow is out), used only for which
   way the blow went and its weight; its kind is blunt unless the move table says
   it cuts or bites. A fighter never struck himself.
3. `place`: where on a fighter a blow met: his own column (capsule: his radius
   and height from the simulation), the near side to the striker, at the height
   of the swing or of the thing thrown. The burst's size is by the body's size as
   for a creature of that size.
4. `hitfx`: `watch`, `Stricken`, `body_of` and `dead` go to `BODIES`. The body's
   answer (paling, rock about the feet, shove, a kill's held shove) is put on the
   fighter's rig after it is posed: find where `game::models` places the skinned
   body and its materials, and how the twins (`Twins`) can pale them without a
   new material kind (a new pipeline must be in `warm`). The camera and the aim
   never move with it. It must sit on top of the simulation's own stun pose and
   shudder, not fight them: judge it.
5. On the watched seat's own body: burst, paling, rock; no number and no total.
   On every other fighter, all of it.
6. A blocked blow that takes no health shows nothing of this.
7. The Reaver's own `impact.rs` stays exactly as it is.
8. No allocation in `view`'s frame path; `view/tests/budget.rs` holds it. No
   change in `crates/sim`, `play`, `net`. Colours only from `crates/look`.
9. Tests, in `crates/view/tests/hits.rs`: a fighter struck gives a blow with the
   right striker and amount; a kill is a kill; a respawn, a heal, a rollback and a
   new round give none; a blow that is blocked gives none; no number on the
   watched seat; the crosshair's tests still pass unchanged.
10. Pictures: versus, two fighters, before and after, each struck by each of
    three kinds of move, from the striker's camera (`DEMO=1 SHOT_PRESS=...
    SHOT_PRESS2=... SHOT_FILM=...`, `target/look-film.py`), in
    `docs/world/look22/hits/struck_*.mp4` or `.jpg`.

Builds go through `/home/user/video-game/target/look-queue.sh` (one cargo at a
time; a gate may hold it for ten minutes) and `./scripts/cargo.sh`. Work in
`/home/user/video-game/.claude/worktrees/summit`, branch `look22/struck`. Commit
after every step. The disk has 5 GB: no debug build of `game`; `cargo check -p
game` and one release build through `./scripts/game-bin.sh`. At most two games
running at once.
