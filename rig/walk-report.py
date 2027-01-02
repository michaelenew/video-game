#!/usr/bin/env python3
"""walk-report.py: one blind walk's evidence as a short markdown section, from the
rig's play log and the tester's final report. No transcript reading by a lead.

Usage: walk-report.py LOG [--report REPORT.txt] [--marker REGEX] [--title T]
                      [--model NAME | --transcript agent-<id>.jsonl]  (records which model walked)
                          [--samples N] [--stall-m M] [--stall-s S]

LOG      /tmp/blind-logs/slotN-<time>-runK.log  (`ls -t /tmp/blind-logs/slotN-*`)
REPORT   the tester's final message (a file, or `-` for stdin); optional
MARKER   regex that marks a lure's reached cue in a REPLY line, matched against the line
         with its leading whitespace stripped (so `^lure (reached|seen): ` works).
         The default is the regex `cue[: ]`, matching a line such as `cue A1 nest`.
Game time is counted from the frame of the first `start` reply (a scenario may begin at
f8955), not from frame 0. One log is one run: play-mcp.py starts a new file on every
`start`, `restart` and relaunch.
Log format (rig/play-mcp.py): `<utc> KIND` then the text indented four spaces. KIND is
SERVER START, GREETING, CALL (the command), REPLY, IMAGE, BUILD. A reply's state line is
`t=<frame> <class> hp<a>/<b> ... @<x>,<z> y<y> look <yaw>/<pitch>`; the last line after
time ran is `woke: <reason> ...`. Python 3 standard library only.
"""
import math, re, sys

STATE = re.compile(r"^t=(\d+) [^@]*?\bhp(\d+)/(\d+).*?@(-?[\d.]+),(-?[\d.]+) y(-?[\d.]+)")
HEAD = re.compile(r"^(\d{4}-\d\d-\d\dT[\d:.]+Z) ([A-Z][A-Z ]*)$")
FPS = 60.0


def parse(path):
    """-> list of dict(kind, ts, text) in order."""
    out, cur = [], None
    with open(path, encoding="utf-8", errors="replace") as f:
        for raw in f:
            raw = raw.rstrip("\n")
            m = HEAD.match(raw)
            if m:
                cur = {"ts": m.group(1), "kind": m.group(2), "lines": []}
                out.append(cur)
            elif cur is not None:
                cur["lines"].append(raw[4:] if raw.startswith("    ") else raw)
    for e in out:
        e["text"] = "\n".join(e["lines"])
    return out


def walk(entries):
    """Pair each CALL with its REPLY; track the frame and position after each."""
    steps, frame, pos, hp = [], 0, None, None
    pending = None
    for e in entries:
        if e["kind"] == "CALL":
            pending = e["text"].strip()
        elif e["kind"] == "REPLY":
            text = e["text"]
            last = None
            for l in text.splitlines():
                m = STATE.match(l.strip())
                if m:
                    last = m
            if last:
                frame = int(last.group(1))
                hp = (int(last.group(2)), int(last.group(3)))
                pos = (float(last.group(4)), float(last.group(5)), float(last.group(6)))
            word = (pending or "").split()[0] if pending else ""
            steps.append({"cmd": pending, "reply": text, "frame": frame, "pos": pos, "hp": hp,
                          "ts": e["ts"], "fork": word == "fork"})
            pending = None
    return steps


def played(steps, base):
    """Frames of play from the `start` at `base`, summed forward. A fork (`fork`, the
    review strip) is a new run from an earlier picture: its frame starts the count
    again and is not counted as time passed."""
    total, prev = 0, base
    for s in steps:
        if s["fork"]:
            prev = s["frame"]
            continue
        if s["frame"] > prev:
            total += s["frame"] - prev
        prev = s["frame"]
    return total


def d2(a, b):
    return math.hypot(a[0] - b[0], a[1] - b[1])


def secs(f):
    return f / FPS


def mmss(s):
    return "%d:%02d" % (int(s) // 60, int(s) % 60)


HOP = re.compile(r"^hop (\d+): (\w+) -- from @(-?[\d.]+),(-?[\d.]+) y(-?[\d.]+) "
                 r"to @(-?[\d.]+),(-?[\d.]+) y(-?[\d.]+)$")
NEAR = 2.0  # misses that took off within this of each other (metres, flat) are one place


def hop_lines(steps):
    """The Hops section: every `hop` reply's own first line."""
    hops = []
    for s in steps:
        if not (s["cmd"] or "").startswith(("hop ", "hop;")) and (s["cmd"] or "") != "hop":
            continue
        for l in s["reply"].splitlines():
            m = HOP.match(l.strip())
            if m:
                x0, z0, y0, x1, z1, y1 = map(float, m.group(3, 4, 5, 6, 7, 8))
                hops.append((m.group(2), (x0, z0, y0), (x1, z1, y1)))
    if not hops:
        return []
    count = lambda w: sum(1 for h in hops if h[0] == w)
    out = ["- **Hops**: %d (made %d, landed %d, missed %d, by the hands %d, in the water %d)" % (
        len(hops), count("made"), count("landed"), count("missed"), count("hands"), count("water"))]
    misses = [h for h in hops if h[0] in ("missed", "hands", "water")]
    for word, a, b in misses[:12]:
        out.append("  - %s: from @%.0f,%.0f y%.0f to @%.0f,%.0f y%.0f" % (
            word, a[0], a[1], a[2], b[0], b[1], b[2]))
    places = []  # (first take-off, how many)
    for _, a, _ in misses:
        for p in places:
            if d2(p[0], a) <= NEAR:
                p[1] += 1
                break
        else:
            places.append([a, 1])
    again = ["%d from @%.0f,%.0f y%.0f" % (n, a[0], a[1], a[2]) for a, n in places if n > 1]
    if again:
        out.append("  - missed again from the same place: " + "; ".join(again))
    return out


PASSED = re.compile(r"^passed walk=(\d+)s lines=(\d+) empty=(\d+)s(?: at=@(-?\d+),(-?\d+))?")


def passed(steps):
    """'What was passed', from the side lines a long walk leaves in its reply's log
    record: the walks, their lines, and the longest stretch with nothing in it."""
    walks = [(m, s["frame"]) for s in steps for l in s["reply"].splitlines()
             for m in [PASSED.match(l)] if m]
    if not walks:
        return "no long walk"
    worst, frame = max(walks, key=lambda w: int(w[0].group(3)))
    text = "%d long walks (%d s), %d lines" % (
        len(walks), sum(int(m.group(1)) for m, _ in walks), sum(int(m.group(2)) for m, _ in walks))
    if int(worst.group(3)) == 0:
        return text + "; no stretch with nothing in it"
    return text + "; longest stretch with nothing: %s s at @%s,%s (walk ending f%d)" % (
        worst.group(3), worst.group(4), worst.group(5), frame)


EARLY = re.compile(r"^REACTION early press frame=(\d+) key=(\w+) after=(\d+) of=(\w+) limit=(\d+)$")


CHAINED = re.compile(r"^REACTION chained answer frame=(\d+) key=(\w+) after=(\d+) of=(\w+)$")


def chained(steps):
    """Answers begun in the command line their threat first showed in (`step 60 wake;
    raw a+dodge 6`): the tester had not read it. None if there are none."""
    got = [m for s in steps for l in s["reply"].splitlines() for m in [CHAINED.match(l.strip())] if m]
    if not got:
        return None
    return "%d, pressed before the reply that showed it was read: %s%s" % (
        len(got), "; ".join("f%s %s %s after %s" % m.group(1, 2, 3, 4) for m in got[:8]),
        " ... +%d more" % (len(got) - 8) if len(got) > 8 else "")


def early(steps):
    """Presses sooner after something showed than a hand could answer it
    (`play --sight screen` leaves a side line for each), or None if there are none."""
    got = [m for s in steps for l in s["reply"].splitlines() for m in [EARLY.match(l.strip())] if m]
    if not got:
        return None
    return "%d, sooner than %s frames after something showed: %s%s" % (
        len(got), got[0].group(5),
        "; ".join("f%s %s %s after %s" % m.group(1, 2, 3, 4) for m in got[:8]),
        " ... +%d more" % (len(got) - 8) if len(got) > 8 else "")


def section_report(text):
    """Pick the tester's wants and stopping words out of its report."""
    wants, stop, in3b, in4 = [], [], False, False
    for l in text.splitlines():
        s = l.strip()
        if re.match(r"^3b\.", s):
            in3b, in4 = True, False
            continue
        if re.match(r"^4\.", s):
            in3b, in4 = False, True
            continue
        if re.match(r"^[0-9]+\.", s) or re.match(r"^3\.", s):
            in3b = in4 = False
        if not s:
            continue
        if in4:
            wants.append(s)
        elif in3b:
            stop.append(s)
        elif re.search(r"\bI wish\b|\bI wanted to\b|\bnext, I\b|\bI would have\b|\bstill wanted\b", s, re.I):
            wants.append(s)
    return wants, stop


def tester_model(given, transcript):
    """Which model walked: --model if the runner passed it, else the model the
    tester's own transcript records (its .meta.json beside it, or the first
    assistant message's `model`)."""
    if given:
        return given
    if not transcript:
        return "unknown (pass --model or --transcript)"
    import json
    import os
    meta = transcript[:-len(".jsonl")] + ".meta.json" if transcript.endswith(".jsonl") else None
    try:
        if meta and os.path.exists(meta):
            m = json.load(open(meta, encoding="utf-8")).get("model")
            if m:
                return m
        for line in open(transcript, encoding="utf-8"):
            try:
                rec = json.loads(line)
            except ValueError:
                continue
            m = (rec.get("message") or {}).get("model") if isinstance(rec, dict) else None
            if m:
                return m
    except OSError as e:
        return "unknown (%s)" % e
    return "unknown (not recorded in the transcript)"


def main(argv):
    if not argv or argv[0] in ("-h", "--help"):
        sys.stderr.write(__doc__)
        return 2
    opt = {"--report": None, "--model": None, "--transcript": None, "--marker": r"cue[: ]", "--title": None, "--samples": "8",
           "--stall-m": "4", "--stall-s": "15"}
    args = []
    i = 0
    while i < len(argv):
        if argv[i] in opt and i + 1 < len(argv):
            opt[argv[i]] = argv[i + 1]
            i += 2
        else:
            args.append(argv[i])
            i += 1
    if len(args) != 1:
        sys.stderr.write(__doc__)
        return 2
    try:
        entries = parse(args[0])
    except OSError as e:
        sys.stderr.write("walk-report: %s\n" % e)
        return 2
    steps = walk(entries)
    marker = re.compile(opt["--marker"], re.I)
    rep = ""
    if opt["--report"]:
        rep = sys.stdin.read() if opt["--report"] == "-" else open(opt["--report"], encoding="utf-8").read()

    out = []
    P = out.append
    P("### %s" % (opt["--title"] or args[0].split("/")[-1]))
    sights = [e["text"].strip() for e in entries if e["kind"] == "SIGHT"]
    sight = sights[-1] if sights else "text (no SIGHT record: an older log)"  # the last: the mode the game was launched in
    P("- **Sight mode**: %s" % sight)
    P("- **Tester model**: %s" % tester_model(opt["--model"], opt["--transcript"]))
    if any(e["kind"] == "HANDS" for e in entries):
        P("- **Hands mode**: the jumps were the tester's own (`climb` off, `go` only walked)")
    calls = [s for s in steps if s["cmd"]]
    forks = [s["cmd"] for s in calls if s["fork"]]
    started = [s for s in calls if s["cmd"].startswith("start")]
    # a scenario can start late (f8955): count from the frame of THIS run's `start` reply
    base = next((s["frame"] for s in started if s["pos"]), 0)
    frames = played(steps, base) if steps else 0
    t0, t1 = (entries[0]["ts"], entries[-1]["ts"]) if entries else ("?", "?")
    P("- **Played**: %d frames = %.0f s of game time (%s), %d commands; began %s, ended %s (log time)."
      % (frames, secs(frames), mmss(secs(frames)), len(calls), t0[11:19], t1[11:19]))
    if started:
        P("- **Started**: `%s`" % started[0]["cmd"])
    if forks:
        P("- **Forks** (review strip; time after one is counted from where it starts): %s"
          % ", ".join("`%s`" % f for f in forks[:8]))

    # first looks and goings
    looks = [s for s in calls if re.match(r"(look|eye|obs|o\b|watch)", s["cmd"])][:4]
    goes = [s for s in calls if re.search(r"\bdo (goto|approach)\b|\braw\b.*\bw\b", s["cmd"])][:5]
    P("- **First looked**: " + ("; ".join("f%d `%s`" % (s["frame"], s["cmd"]) for s in looks) or "never"))
    P("- **First went**: " + ("; ".join("f%d `%s`" % (s["frame"], s["cmd"]) for s in goes) or "nowhere by command"))
    pts = [s for s in steps if s["pos"] and (s["cmd"] or "").split(" ")[0] not in ("help", "list", "kit")]
    if pts:
        n = max(2, int(opt["--samples"]))
        idx = sorted(set(round(k * (len(pts) - 1) / (n - 1)) for k in range(n)))
        P("- **Positions** (frame @x,z y): " + "; ".join(
            "f%d @%.0f,%.0f y%.0f" % (pts[k]["frame"], pts[k]["pos"][0], pts[k]["pos"][1], pts[k]["pos"][2])
            for k in idx))
        start = pts[0]["pos"]
        far = max(pts, key=lambda s: d2(s["pos"], start))
        end = pts[-1]
        P("- **Farthest from the start**: %.0f m at f%d; ended %.0f m from the start at f%d%s." % (
            d2(far["pos"], start), far["frame"], d2(end["pos"], start), end["frame"],
            " (turned back: it ended well inside its farthest point)"
            if d2(far["pos"], start) > 30 and d2(end["pos"], start) < 0.6 * d2(far["pos"], start) else ""))

    # lures
    seen = {}
    for s in steps:
        if (s["cmd"] or "").split(" ")[0] in ("help", "list", "kit"):
            continue  # the game's own manual is not a sighting
        for l in s["reply"].splitlines():
            name = l.strip()  # the log's lines are indented: match without the margin
            if marker.search(name):
                seen.setdefault(name, s["frame"])
    P("- **Lures reached** (marker `%s`): %s" % (opt["--marker"], "; ".join(
        "f%d `%s`" % (f, n[:80]) for n, f in sorted(seen.items(), key=lambda kv: kv[1])) or "none"))

    P("- **What was passed**: " + passed(steps))
    if early(steps):
        P("- **Early presses**: " + early(steps))
    if chained(steps):
        P("- **Chained answers**: " + chained(steps))

    # stuck / stalls
    stuck = []
    for s in steps:
        for l in s["reply"].splitlines():
            # `go`/`climb`/`get away` (the bot) kick out as slow, cannot, unseen.
            if re.match(r"woke: (stuck|slow|cannot|unseen)\b", l) or "error" in l[:6]:
                stuck.append("f%d `%s` -> %s" % (s["frame"], s["cmd"], l.strip()))
    P("- **Stuck / refused**: " + ("; ".join(stuck[:8]) + (" ... +%d more" % (len(stuck) - 8) if len(stuck) > 8 else "")
                                  if stuck else "none"))
    stalls, win = [], []
    m_, s_ = float(opt["--stall-m"]), float(opt["--stall-s"])
    anchor = None
    for s in pts:
        if anchor is None or d2(s["pos"], anchor["pos"]) > m_:
            if anchor is not None and secs(win_end - anchor["frame"]) >= s_:
                stalls.append((anchor["frame"], win_end, anchor["pos"]))
            anchor = s
        win_end = s["frame"]
    if anchor is not None and secs(win_end - anchor["frame"]) >= s_:
        stalls.append((anchor["frame"], win_end, anchor["pos"]))
    P("- **Stalls** (within %.0f m for %.0f s or more): %s" % (m_, s_, "; ".join(
        "f%d-f%d (%.0f s) at %.0f,%.0f" % (a, b, secs(b - a), p[0], p[1]) for a, b, p in stalls[:8]) or "none"))

    # deaths
    deaths = []
    for s in steps:
        r = s["reply"]
        if (s["cmd"] or "").split(" ")[0] in ("help", "list", "kit"):
            continue
        if re.search(r"^woke: (dead|fell)|^\s*ev (f\d+ |\+\d+ )?(fell|dead)\b|^\s*ev .*\byou (die|died)\b", r, re.M | re.I):
            kind = "fell/put back" if re.search(r"^woke: fell|ev [^\n]*fell", r, re.M) else "died"
            deaths.append("f%d %s (`%s`)" % (s["frame"], kind, s["cmd"]))
    if steps and steps[-1]["hp"] and steps[-1]["hp"][0] <= 0:
        deaths.append("f%d ended at 0 hp" % steps[-1]["frame"])
    P("- **Deaths / put back**: " + ("; ".join(deaths[:8]) if deaths else "none"))
    last = steps[-1] if steps else None
    if last:
        wk = [l for l in last["reply"].splitlines() if l.startswith("woke:")]
        P("- **Last reply** f%d after `%s`: %s" % (last["frame"], last["cmd"], wk[0] if wk else "(no woke line)"))

    out.extend(hop_lines(steps))

    # the tester's own words
    if rep:
        wants, stop = section_report(rep)
        P("- **What it said it wanted** (its words):")
        for w in wants[:20] or ["(nothing found: no section 4 / 'I wish' lines)"]:
            P("  - " + w)
        P("- **Why it said it stopped** (section 3b):")
        for w in stop[:8] or ["(no section 3b in the report)"]:
            P("  - " + w)
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
