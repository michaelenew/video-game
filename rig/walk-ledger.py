#!/usr/bin/env python3
"""walk-ledger.py: where the first hour's minutes went, for blind walks, from the run logs.

    python3 rig/walk-ledger.py <run log> [<run log> ...] [--md]

One row a log, the minutes of game time (frames / 60, as the rig counts them) spent in each
stretch of the first hour, from events the log shows. A stretch not reached is "-". A walk that
starts in the camp (`start harrowgate ...`, `recruit_camp`, `recruit_hunt`, `recruit_hunter ...`) has no stretches before the camp. The same stretches
are printed for the scripted pilot by `tell journey <class>` (its "LEDGER" block), so a change to
the first hour is read against the owner's 45-55 minutes to the class advancement (docs/context/intent/
first-hour-length.md).

Stretches (each ends at the event named):
  wreck      wake -> first frame more than 40 m from where it woke (the wagon and its loot)
  walk       -> first frame 530 m or more along the fall's approach (z >= 530)
  climb      -> first frame at the top of the fall (y >= 188): the lifts and the stones
  summit     -> leaving the top with the column ("the relief party reaches Harrowgate"), still a Recruit
  camp       -> the first sight of the quarry (b65) in camp: wandering, finding it
  hunt       -> the quarry plate lifted
  plate      -> the class taken at a camp hunter ("You become the <Class>.")
  notch      -> the hunter's notch ("cuts a notch"), the same press as the class since 2027-01-02, so 0:00
`choice@` is not a stretch: it is the game time of the class taken, which is what the owner's 45-55
minutes are measured to. Logs of the order before 2027-01-02 still read: there the class was taken at the
summit ("You travel with the hunters to Harrowgate" ends `summit` and is the choice) and `plate` ends at the notch.
Also counted per stretch: THREATS (a creature's wind-up within 15 m, the moments a tester had to act to
avoid harm; one per `ev ... windup ... d<m>` line; the screen-only mode scrubs that line, so its walks
count '-') and BLOWS taken (`ev hit`, or 'you are struck' in screen mode). Also counted: deaths (`ev dead` / 'you died'), and the first frame of a lesson ("(N left)").
A walk is the game time of its log; a frame counter that rewinds (`fork`) is not handled.
"""
import re
import sys

STATUS = re.compile(r"^\s+t=(\d+) \S.*? @(-?[\d.]+),(-?[\d.]+) y(-?[\d.]+)")
HEADER = re.compile(r"^\d{4}-\d\d-\d\dT[\d:.]+Z (\S+)")
NAMES = ["wreck", "walk", "climb", "summit", "camp", "hunt", "plate", "notch"]
BEFORE_CAMP = NAMES[:4]
OLD_ORDER = "travel with the hunters to Harrowgate"
ARRIVED = "the relief party reaches Harrowgate"


def mmss(frames):
    if frames is None:
        return "-"
    s = int(round(frames / 60))
    return "%d:%02d" % (s // 60, s % 60)


def ledger(path):
    kind = None
    frame, pos = 0, None
    in_camp = False
    wake = None
    ev = {}
    deaths = 0
    lesson = None
    started = False
    last = 0
    counts = {n: [0, 0] for n in NAMES}  # stretch -> [threats, blows taken]
    screen_words = False
    pending = []  # events printed above their reply's own status line: dated by that line
    lines = open(path, encoding="utf-8", errors="replace").read().splitlines()
    for line in lines:
        m = HEADER.match(line)
        if m:
            kind = m.group(1)
            continue
        if kind == "CALL" and line.strip().startswith("start ") and not started:
            started = True
            if re.search(r"start (harrowgate|recruit_)", line):
                in_camp = True
                ev["__camp_from_start"] = True
            continue
        if kind not in ("REPLY", "GREETING"):
            continue
        s = STATUS.match(line)
        if s:
            frame = int(s.group(1))
            # `recruit_hunt` plays its road in before the first reply: a walk from
            # the camp is counted from the first frame the tester was given.
            if in_camp and ev.get("__camp_from_start"):
                ev.setdefault("__from", frame)
            x, z, y = float(s.group(2)), float(s.group(3)), float(s.group(4))
            last = max(last, frame)
            for name in pending:
                ev[name] = frame
            pending = []
            if not in_camp:
                if wake is None:
                    wake = (x, z)
                if "wreck" not in ev and ((x - wake[0]) ** 2 + (z - wake[1]) ** 2) ** 0.5 > 40:
                    ev["wreck"] = frame
                if "walk" not in ev and z >= 530:
                    ev["walk"] = frame
                if "climb" not in ev and y >= 188:
                    ev["climb"] = frame
        if (OLD_ORDER in line or ARRIVED in line) and "summit" not in ev and not in_camp:
            ended = ["summit", "choice"] if OLD_ORDER in line else ["summit"]
            pending.extend(ended)
            for name in ended:
                ev[name] = frame
            in_camp = True
        if in_camp:
            if "camp" not in ev and re.search(r"\bb65\b", line):
                ev["camp"] = frame
            if lesson is None and re.search(r"\(\d+ left\)", line):
                lesson = frame
            if "You lift the quarry plate" in line and "hunt" not in ev:
                pending.append("hunt")
                ev["hunt"] = frame
            if re.search(r"\bYou become the .+\.", line) and "choice" not in ev:
                pending.extend(["plate", "choice"])
                ev["plate"] = ev["choice"] = frame
            if "cuts a notch" in line and "notch" not in ev:
                # A log from before the order changed has no class here: the notch ends `plate`.
                ended = ["notch"] if "plate" in ev else ["plate", "notch"]
                pending.extend(ended)
                for name in ended:
                    ev[name] = frame
        if re.search(r"ev dead\b|you died", line):
            deaths += 1
        here = next((n for n in NAMES if n not in ev and not (ev.get("__camp_from_start") and n in BEFORE_CAMP)), "notch")
        w = re.search(r"\bev (?:\+\d+ )?windup .*\bd(\d+)\s*$", line)
        if w and int(w.group(1)) <= 15:
            counts[here][0] += 1
        if re.search(r"\bev (?:\+\d+ )?hit\b", line) or "you are struck" in line:
            counts[here][1] += 1
        if "you are struck" in line or "your bar drops" in line:
            screen_words = True
    ev["__counts"] = counts
    ev["__screen"] = screen_words
    return ev, lesson, deaths, last


def cell(c, screen):
    """threats/blows for one stretch; '-' for threats where the mode scrubs the wind-up line."""
    if screen:
        return "-/%d" % c[1]
    return "%d/%d" % (c[0], c[1]) if c[0] or c[1] else "0"


def rows(path):
    ev, lesson, deaths, last = ledger(path)
    camp_start = ev.get("__camp_from_start")
    began = ev.get("__from", 0)
    prev = began
    out = []
    for n in NAMES:
        if n in BEFORE_CAMP and camp_start:
            out.append(None)
            continue
        f = ev.get(n)
        if f is None:
            out.append(None)
            continue
        out.append(f - prev)
        prev = f
    return out, lesson and max(0, lesson - began), deaths, max(0, last - began), camp_start


def main(argv):
    md = "--md" in argv
    paths = [a for a in argv if not a.startswith("--")]
    if not paths:
        sys.stderr.write(__doc__)
        return 2
    head = ["walk"] + NAMES + ["choice@", "played", "lesson@", "deaths"]
    table = [head]
    per = [["walk (threats/blows)"] + NAMES]
    for p in paths:
        r, lesson, deaths, last, camp = rows(p)
        name = re.sub(r"^.*/", "", p)
        seen = ledger(p)[0]
        choice = seen.get("choice")
        choice = choice and choice - seen.get("__from", 0)
        table.append([name] + [mmss(v) for v in r] + [mmss(choice), mmss(last), mmss(lesson) if lesson is not None else "-", str(deaths)])
        cnt = ledger(p)[0]["__counts"]
        screen = ledger(p)[0]["__screen"]
        per.append([name] + [cell(cnt[n], screen) for n in NAMES])
    if "--counts" in argv:
        head, table = per[0], per
    if md:
        print("| " + " | ".join(head) + " |")
        print("|" + " --- |" * len(head))
        for row in table[1:]:
            print("| " + " | ".join(row) + " |")
    else:
        w = [max(len(row[i]) for row in table) for i in range(len(head))]
        for row in table:
            print("  ".join(c.ljust(w[i]) for i, c in enumerate(row)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
