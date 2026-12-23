#!/usr/bin/env python3
"""walk-status.py: did this blind run meet the session minimum?

Usage: walk-status.py <slot run log>

Prints `met: ...` and exits 0 when the run played >= 36000 frames (10:00) from its
`start` reply, or died, or the game ended (`woke: dead|won|over`, or hp 0). Otherwise
prints `not met: ...`, then the exact neutral message the runner sends back to the SAME
tester (SendMessage to its agent id), and exits 1. Exit 2 is a log it cannot read.
It says nothing about the world, and neither does the message.
Python 3 standard library only.
"""
import re, sys

MIN_FRAMES = 36000
STATE = re.compile(r"\bt=(\d+) [^@]*?\bhp(\d+)/(\d+)")
FRAME = re.compile(r"\bt=(\d+)")
WORLD = re.compile(r"^\s*start\s+underfall(?:_walk|_lake|_range|_deep|_stones)?\b")
OVER = re.compile(r"^\s*woke: (dead|won|over)\b", re.M)
HEAD = re.compile(r"^\d{4}-\d\d-\d\dT[\d:.]+Z ([A-Z][A-Z ]*)$")


def mmss(frames):
    s = max(0, frames) // 60
    return "%d:%02d" % (s // 60, s % 60)


def neutral_message(played):
    """The only words a tester is ever sent for stopping short."""
    return ("The session is not over: you have played %s of at least 10:00. "
            "Keep playing; try something you have not tried yet." % mmss(played))


def status(path):
    """-> (frames since start, ended, why)"""
    kind, lines, recs = None, [], []
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            raw = raw.rstrip("\n")
            m = HEAD.match(raw)
            if m:
                if kind:
                    recs.append((kind, "\n".join(lines)))
                kind, lines = m.group(1), []
            elif kind:
                lines.append(raw[4:] if raw.startswith("    ") else raw)
    if kind:
        recs.append((kind, "\n".join(lines)))
    base = last = None
    total = 0
    ended = None
    awaiting_start = False
    goes_on = False   # the run is on an Underfall map: a death is a waking
    for kind, text in recs:
        if kind == "CALL":
            awaiting_start = bool(re.match(r"\s*start\b", text))
            if awaiting_start:
                goes_on = bool(WORLD.match(text))
                ended = None
        elif kind == "REPLY":
            frames = [int(m.group(1)) for m in FRAME.finditer(text)]
            if frames:
                if awaiting_start and base is None:
                    base = last = frames[0]
                # Summed forward: a `fork` rewinds the clock, not the session.
                if base is not None:
                    total += max(0, frames[-1] - last)
                    last = frames[-1]
            awaiting_start = False
            m = None if goes_on else OVER.search(text)
            if m:
                ended = "woke: " + m.group(1)
            for m in STATE.finditer(text):
                if int(m.group(2)) <= 0 and not goes_on:
                    ended = "hp 0"
    return total, ended


def main(argv):
    if len(argv) != 1 or argv[0] in ("-h", "--help"):
        sys.stderr.write(__doc__)
        return 2
    try:
        played, ended = status(argv[0])
    except OSError as e:
        sys.stderr.write("walk-status: %s\n" % e)
        return 2
    if played >= MIN_FRAMES:
        print("met: played %s of at least 10:00" % mmss(played))
        return 0
    if ended:
        print("met: ended (%s) at %s" % (ended, mmss(played)))
        return 0
    print("not met: played %s of at least 10:00. Send this to the same tester:" % mmss(played))
    print(neutral_message(played))
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
