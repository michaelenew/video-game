# How a hit is shown, in the game (2026-12-24)

On by default; `--hits off` (`?hits=off`) is the game as it was. The numbers are the Systems lead's (`view::hits`, `game::hits`), the line, rings, shards, tint and shove are Look's (`game::hitfx`).

| Film | What | What is wrong |
| --- | --- | --- |
| [both_ridgeback_nine](both_ridgeback_nine.gif), [sheet](both_ridgeback_sheet.jpg) | light blows of 14 in quick order on the largest body: one stream, the total always above the bar | at their closest the 14s lie partly on one another |
| [both_kill_string](both_kill_string.gif), [sheet](both_kill_string_sheet.jpg) | the Champion's sword on one of the Underfall's animals, on dry ground, to the kill (red, larger, the total jumps) | the Underfall is dark there; filmed every sixth frame, so a hit's first instant falls between two pictures. Taken before the figures were cut once: in some pictures the bar and numbers are missing, which is the fault that was mended |
| [both_recruit](both_recruit.gif), [sheet](both_recruit_sheet.jpg) | the recruit's spear, in the shallows | an earlier version of the numbers, and of the splash, now smaller |
| [before](before.gif), [sheet](before_sheet.jpg) | the Ridgeback blows as the game was | |
| [page_hit](page_hit.jpg), [page_pack](page_pack.jpg) | the browser, nothing asked for: a hit on a gnawer; a pack round the fighter | in the second, bars stack in the air away from their animals: mended since |
| [pack_bars](pack_bars.jpg) | the same pack after: each bar over its own animal, faint where it crosses the fighter | |
| [kill_both](kill_both.jpg) | Look's kill (e276d3ad) with the red number and the total's jump, every second frame | the 445 behind it is the filming's own, which took the health off first |
| [kill_same_frame](kill_same_frame.jpg) | the kill frame by frame: burst, number and total start in one picture | the 445 is the filming's own |
| [far_numbers](far_numbers.jpg) | the Ridgeback's fourteens after the floor was raised | the oldest still lie partly on one another |

The rules are at the top of `crates/view/src/hits.rs`: half the body's size as seen, no more, far off as near, and none starting under 17 px or shrinking under 13; one start and one path whatever the body.

## The "!" numbers (2026-12-26)

Each film is real time. The creature is stood still with its head where the film wants it (`SHOT_TALLY`, which in a hunt now puts the marks on the creature).

| Film | What | What is wrong |
| --- | --- | --- |
| [champion_sweet](champion_sweet.gif), [sheet](champion_sweet_sheet.jpg) | the sword, twice on the same Ridgeback: left pressed as soon as may be (100, 65, 74, 104), right pressed on the beat (129!, 85!, 98!, 141!) | the newest "!" lies partly over the one before it |
| [reaver_waterfall](reaver_waterfall.gif), [sheet](reaver_waterfall_sheet.jpg) | a Reave on five marks: 167, then 53, 78, 100, 125, 222! | a number dropping into its place, and the "!" snapping in, cover the ones above for a few frames |
| [reaver_waterfall_fighter](reaver_waterfall_fighter.gif), [sheet](reaver_waterfall_fighter_sheet.jpg) | the same on a fighter: 70, then 22, 32, 42, 51, 93! | the numbers are small from her own camera at this distance |
