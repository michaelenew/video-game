# Round 14: the climb is fallen rock, and two testers got out (Underfall, 2026-12-22)

Head walked: f845d6fd. Three blind walks, `start underfall novice`, each 10 minutes or more, audits passed.

| Slot | Tester | Highest | What happened |
| --- | --- | --- | --- |
| 1 | Sonnet | **y 197, out** | "the best part ... I did not expect the cave to have a way out at all". Walked 300 m to the mountain, could not climb it, came back and fell into the shaft (278 hp left). |
| 2 | Haiku | y 84 | Went for the "lid hole" up the wrong wall and spent most of the walk at that dead end. |
| 3 | Sonnet | **y 197, out** | Out at frame 34148, 925 hp. Found nothing on top: "flat and empty". |

**What this does and does not show.** A tester says `climb course` and a bot makes the jumps. So it shows that
they find the way and want it, not that the jumps are the right size for a hand.

## Hands of different skill (10 seeds; the same bot on both climbs)

Both columns were run with a trial change to the bot (a time cap waits for a jump to land). It is **not** in the
offered head: it broke `play/tests/wading.rs` at (-88,592), so it went back to the Rig lead.

| To the lookout | Round 13 | Round 14 |
| --- | --- | --- |
| skill 75 | 10/10, median 93 s | 8/10, median 38 s |
| skill 50 | 7/10, median 273 s | **0/10** |

**The foot is worse for a poor hand.** The shore plates were made smaller (330+90 to 200+60 cm) so slips from above
land in deep water. The bot at skill 50 falls in, stops waist-deep against a boulder and stays there. Water is
open behind it, so it is not a trap; the bot's planner does not step out of waist-deep water (known from round 14's
foot13). Tried and taken out: plates of 240, 270, 300 and 330 cm (19 to 57 deadly slips come back), one plate in the
bay at (5.6, 557.6) (1/10), broad plates on the east side only (0 of the runs that finished).

Skill 75 to the lid: **0/5**, 33 falls (round 13: 3/5, median 214 s, 112 falls). No deaths on either.

## Pictures (the Novice's own camera), and what is wrong in each

- `a_from_the_lookout.png`: the climb seen past the pillar. The stones look like mushrooms; the pillar hides the first ones.
- `b_second_stone.png`: on the second stone, now wider. The next stones stack up behind one another behind the
  player's own body, so the next hop is hard to pick out; the fall's edge is a zigzag of flat panes.
- `c_halfway.png`: 82 m up. Every top is one flat tone; the stone stood on is the smallest size.
- `d_exit_west.png`: the first sight outside. The ground is flat and pale, the mountain reads as stacked layers,
  the trees as toys, and the crystal on the left as a pale slab.

## What the testers ran into

- **Nothing at the top.** Both who got out said so, and both walked to the mountain and found it cannot be climbed.
- **"Lid hole" draws testers up a wall with no way on**: this round's slot 2, last round's slot 3.
- **Creatures listed a few metres off that they could not see** (slots 1 and 3).
- **The camera against a wall** shows flat grey (slot 1, five times).
