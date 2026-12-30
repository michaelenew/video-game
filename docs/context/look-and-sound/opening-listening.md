# Earlier opening sound checks

See [game sound](../sound.md) for the current listening procedure. The timings and measurements below belong to earlier takes.

## Prior review • 2026-12-30 • camera a4d12fff4 and 4,298-tick take

The earlier 4,088-tick bowl recording obscured the order of events. The break
read as one explosion and the release as a metallic clang. Auditioning the
new sources in isolation exposed a pitched gravel rattle and regular late
knocks. Independent listening to paired takes identified sharp double
bangs like gunfire. The rope release had two close attacks. Keep the first contact dry and let tension escape
as a longer hiss. The loaded whip should carry farther than a slack release.
Scatter high, small impacts down the shaft and leave room for the deck.

Independent listening to an intermediate mix picked out a pitched metallic game cue
and a flutter like automatic fire. Two catches on tick 1843 used a long ringing
mode. Shortened and damped the bite. The seven shelf sounds and two lines tightening were
stacking sharp attacks after the break. Keep the loaded plate impact, a single
fissure crack, then overlapping slides with loose grit, giving the axe room.

In this recording only, the moving back first sounds on tick 2546, the first
trunk gives at 2672, and its crown lands at 2714. The roof first fails at 3266.
One rope parts at 3411. The other drum pays out fast, nearly stops, then reaches
150 m on tick 3839. Listen for the hard stop before the sled accelerates. The
deck crosses below the rim at 3983 and the scraping should give way to air.
These ticks locate listening examples only. Play the no-breach test
`crest_fells_trees_without_sounding_a_breach` and the drum test
`loaded_line_pays_out_then_meets_its_stop_once` when changing the cues.

Both stereo review renders matched their recording checksums. The 895-tick
column gave 162 starts, 11 voices at peak, −27.4 LUFS and −10.2 dB true peak.
The bowl gave 1,080 starts, 20 voices at peak, −20.1 LUFS and −1.4 dB true peak.
No starts dropped at the tick cap. The bowl's raw peak was 1.642 before limiting.
In the revised excerpts the paired hooks have lost the high chime, the drum stop
cuts through and the last wind no longer pumps rhythmically. Some closely spaced
wood and earth attacks still sound alike in mono. Listen for that confusion in
motion and recheck against the waterfall in live play before sign-off.

## Earlier baseline • roof before back • 895 + 4088 ticks

Compared the old film and revoiced old inputs in pairs. Auditioned the new recordings
and the isolated break. Replaced the horn-like wind-up, shortened the metallic ring,
softened the sustained movement and thinned massed footfalls after the first pass.
The pulls now register separately from the cut, and the descent carries through.
The tumbling stone and the eruption still share a low, explosive colour. Check their
separation and the cart's repeated hardware sounds on speakers during the next playtest.
Human and full in-game mix review remain open.

| Take | Starts | Max starts/tick | Peak overlapping voices | Dropped per tick | LUFS integrated | dB true peak |
|---|---:|---:|---:|---:|---:|---:|
| Column | 162 | 2 | 11 | 0 | −27.0 | −9.5 |
| Bowl | 951 | 4 | 16 | 0 | −19.0 | −1.5 |

Both simulation checksums matched. Bowl trace had one eruption at 121, one Clash at 740,
two launches and eight riders securing themselves. The roof gives at 2997, the line parts
at 3142. These numbers are observations for this take, never triggers.

For the playback boundary, run `cargo test -p game sound::tests` and
`cargo test -p tell --lib narrate::`. In the first pass the equivalent targeted
tests ran via direct Rust builds against the available dependencies. A temporary headless
Bevy check also replayed the bowl, positioned the listener from its track and ran
`Soundscape::observe`, `play` and `roar` at 121, 740, 1555, 1767, 2997 and 3142.
Rodio decoded non-silent samples from 2, 4, 1, 1, 1 and 1 spatial one-shots respectively,
plus both bed sources each time. This checks emission and decoding. Device playback,
balance with the bed and the owner's listening judgement still need a live playtest.
