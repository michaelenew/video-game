#!/usr/bin/env python3
"""walk-tape.py: a tape rebuilt from a blind walk's run log, for `tell exchange --tape`.

Usage: walk-tape.py LOG [--out FILE] [--bin PLAY] [--sight MODE] [--hands]

LOG      /tmp/blind-logs/slotN-<time>-runK.log (the format is in walk-report.py)
--out    where the tape goes (default: the log's name with .tape, in the working folder)
--bin    the `play` binary (default: target/release/play). The slot's pinned copy,
         slotN-play.bin beside the log, is named in the output when it is there.
--sight, --hands   what the walk was played with, when the log's own SIGHT or HANDS
         record is wrong. They are written when the log is opened, so a walk made
         ready after that in another mode is launched in a mode the log does not say.

The game is deterministic: the same commands to the same build are the same walk. So
the CALL lines go to `play` in order, as the tester sent them, then a `save` (the rig
swallows a tester's own). Left out: what the rig answered itself (`save`, `restart`, a
refused `start`) and anything before the game was last launched.

The frame, place and health of each reply are then set beside the log's. If they part,
this says at which command and exits 1: the tape is another walk, not the tester's.
Build `play` and `tell` from the commit the walk was played on.
Python 3 standard library only.
"""
import argparse, os, re, shutil, subprocess, sys, tempfile, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RECORD = re.compile(r"^(\d{4}-\d\d-\d\dT[\d:.]+Z) ([A-Z][A-Z ]*)$")
STATE = re.compile(r"^\s*t=(\d+) .*?@(-?[\d.]+,-?[\d.]+)", re.M)
HEALTH = re.compile(r"\bhp(-?\d+)/")
# Replies the rig gave without asking the game.
RIG_SAID = ("error pinned", "saved: your play is kept", "[rig: the game is still being built")
SAME_COMMIT = ("WARNING: `play` and `tell` must both be built from the commit the walk was played on; "
               "on any other, this is another fight.")


class Bad(Exception):
    pass


def records(text):
    """The log as [(time, KIND, body)]."""
    out = []
    for line in text.splitlines():
        m = RECORD.match(line)
        if m:
            out.append((m.group(1), m.group(2), []))
        elif out:
            out[-1][2].append(line[4:] if line.startswith("    ") else line)
    return [(t, kind, "\n".join(body)) for t, kind, body in out]


def calls(recs):
    """[(command, the log's reply or None)] since the game was last launched."""
    out = []
    for _, kind, body in recs:
        if kind in ("RELAUNCH", "RELOAD") or (kind == "CALL" and body.strip() == "restart"):
            out = []
        elif kind == "CALL":
            out.append([body.strip(), None])
        elif kind == "REPLY" and out and out[-1][1] is None:
            out[-1][1] = body
        elif kind == "SIDE" and out and out[-1][1]:
            # The rig adds what the tester never read to the log's reply; the game's own
            # reply does not have it.
            said, side = out[-1][1].split("\n"), re.sub(r"^f\d+ ", "", body)
            if side in said:
                said.reverse()
                said.remove(side)
                said.reverse()
                out[-1][1] = "\n".join(said)
    return out


def sent(pairs):
    """Those the game itself was given, in order."""
    out = []
    for line, reply in pairs:
        if line.split()[:1] == ["save"] or (reply or "").startswith(RIG_SAID):
            continue
        # A `save` inside a chain did reach the game; it changes nothing and would
        # write the tester's path on this machine.
        parts = [p for p in line.split(";") if p.split()[:1] != ["save"]]
        line = line if len(parts) == len(line.split(";")) else ";".join(parts)
        if line in ("quit", "exit"):
            break
        if line.strip():
            out.append((line, reply))
    return out


def plan(text, sight=None, hands=False):
    """(the flags for `play`, [(command, the log's reply)]) from a run log's text."""
    recs = records(text)
    last = {kind: body.strip() for _, kind, body in recs if kind in ("SIGHT", "HANDS")}
    sight = sight or last.get("SIGHT")
    flags = ["--sight", sight] if sight else []
    if hands or last.get("HANDS") == "on":
        flags.append("--hands")
    todo = sent(calls(recs))
    if not any(p.split()[:1] == ["start"] and len(p.split()) > 1
               for line, _ in todo for p in line.split(";")):
        raise Bad("no `start <scenario>` among this log's commands, so there is no walk to rebuild "
                  "(each run has its own log; is this the right one?)")
    return flags, todo


def states(reply):
    """(frame, place, health) of each state line; health is None where the screen hides it."""
    out = []
    for m in STATE.finditer(reply or ""):
        hp = HEALTH.search(m.group(0))
        out.append((m.group(1), m.group(2), hp and hp.group(1)))
    return out


def parted(todo, replies):
    """Where the replay stopped being the walk: (command number, command, log's, ours), or None."""
    for i, (line, was) in enumerate(todo):
        ours = states(replies[i]) if i < len(replies) else []
        if was is None or "[rig: no reply within" in was or "[rig: the game has ended]" in was:
            continue
        theirs = states(was)
        if ours != theirs:
            odd = next((k for k, (o, t) in enumerate(zip(ours, theirs)) if o != t),
                       min(len(ours), len(theirs)))
            pick = lambda s: s[odd] if odd < len(s) else None
            return i + 1, line, pick(theirs), pick(ours)
    return None


def play(binary, flags, lines, out):
    """Play the commands, write the tape to `out`; the game's reply to each."""
    with tempfile.TemporaryDirectory(prefix="walk-tape-") as tmp:
        tape = os.path.join(tmp, "walk.tape")
        text = "".join(l + "\n" for l in lines + ["save " + tape])
        done = subprocess.run([binary] + flags + ["--shots", tmp], input=text, text=True,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        replies = ("\n" + done.stdout).split("\n.\n")
        if not os.path.isfile(tape):
            raise Bad("the game wrote no tape (exit %s); its last words:\n%s"
                      % (done.returncode, done.stdout[-600:].strip()))
        shutil.move(tape, out)
    return replies[1:len(lines) + 1]  # the greeting came first, the save's reply last


def pinned(log, recs):
    """A word on the slot's pinned binary, if it is beside the log."""
    slot = re.match(r"(slot[^-]*)-", os.path.basename(log))
    path = slot and os.path.join(os.path.dirname(os.path.abspath(log)), slot.group(1) + "-play.bin")
    if not path or not os.path.isfile(path):
        return None
    at = time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(os.path.getmtime(path)))
    later = recs and at > recs[-1][0]
    return "this slot's pinned binary: --bin %s (%s)" % (
        path, "copied AFTER this walk ended, so not the one it ran" if later
        else "copied %sZ, before this walk ended" % at)


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("log")
    ap.add_argument("--out")
    ap.add_argument("--bin", default=os.path.join(ROOT, "target", "release", "play"))
    ap.add_argument("--sight")
    ap.add_argument("--hands", action="store_true")
    a = ap.parse_args(argv)
    out = a.out or os.path.splitext(os.path.basename(a.log))[0] + ".tape"
    try:
        with open(a.log, encoding="utf-8", errors="replace") as f:
            text = f.read()
        flags, todo = plan(text, a.sight, a.hands)
        print(SAME_COMMIT)
        note = pinned(a.log, records(text))
        if note:
            print(note)
        print("playing %d commands: %s %s" % (len(todo), a.bin, " ".join(flags)), flush=True)
        replies = play(a.bin, flags, [line for line, _ in todo], out)
    except (Bad, OSError) as e:
        print("walk-tape: %s" % e, file=sys.stderr)
        return 2
    if any(p.split()[:1] == ["fork"] for line, _ in todo for p in line.split(";")):
        print("the walk forks: the tape is the run it ended on, not the ones it left")
    print("tape: %s" % out)
    where = parted(todo, replies)
    if where:
        print("DIVERGED at command %d of %d, `%s`: the walk had %s, this build has %s (frame, place, health). "
              "The tape is NOT the tester's walk from there on." % ((where[0], len(todo)) + where[1:]))
        return 1
    told = sum(bool(states(was)) for _, was in todo)
    if not told:
        print("the log's replies carry no state lines, so nothing says whether this is the same walk")
        return 1
    print("matches the walk: frame and place (and health, where the reply tells it) agree at all %d "
          "commands whose reply has them" % told)
    print("read it: target/release/tell exchange --tape %s" % out)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
