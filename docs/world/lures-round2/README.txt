round 2 run 0: no lure lines (stale slot servers).

The first walk of round 2 (slot 1, `start underfall_walk champion`, one resume) was played on slot
servers loaded from checkout bfbc084, whose rig/play-mcp.py has no `--lure-log`: no lure lines
reached the log, and the replies had no session-time footer. It counts as a played run without lure
evidence. Audit passed (warnings: harness hand-back only). Played 7:35 (27351 frames, f8894-36245) of
the 10:00 minimum (walk-status.py: not met); one resume sent, no more because the rig was found
stale. The tester's report says "I had passed 10 minutes of game time": the log says 7:35.
It killed the brackenmaw (f11331) and the lakestilt leader (f12894), walked ~570 m to a second herd,
did not die (lowest hp 650/1000), and stopped by its own choice. It mentions no lure in the
report. A new runner pinned to the exact commit does the round.
