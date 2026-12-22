#!/usr/bin/env python3
"""walks.py: a lead's one command for a round of blind walks (see rig/README.md).

  walks.py ready <scenario> [class [class class]]   slots free? game built? pin, print prompts
  walks.py status                                   one line a slot
  walks.py collect <dir>                            copy finished reports and words, unpin
  walks.py finish <slot> <transcript.jsonl>         by hand, what the hook does on letting go

`ready` takes --force (take a slot that looks busy) and --stale-ok (run an older build).
A slot is BUSY when its newest run log was written to in the last IDLE seconds, has no
SERVER END and belongs to no finished walk; or when `ready` reserved it in the last IDLE
seconds and no tester has started. --root names the checkout the play servers run from
(found from the running servers otherwise). Python 3 standard library only.
"""
import glob, os, shutil, subprocess, sys, time

sys.dont_write_bytecode = True
import importlib.util

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("walk_stop", os.path.join(HERE, "walk-stop.py"))
ws = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(ws)

SLOTS = (1, 2, 3)
IDLE = 600


def server_root(given=None):
    """The checkout whose rig/slot-start the slot servers read and whose game they run."""
    if given:
        return os.path.abspath(given)
    for proc in glob.glob("/proc/[0-9]*"):
        try:
            with open(proc + "/cmdline", "rb") as f:
                argv = f.read().decode("utf-8", "replace").split("\0")
            for a in argv[1:3]:
                if a.endswith("rig/play-mcp.py"):
                    path = os.path.join(os.readlink(proc + "/cwd"), a)
                    return os.path.dirname(os.path.dirname(os.path.realpath(path)))
        except OSError:
            continue
    if os.environ.get("CLAUDE_PROJECT_DIR"):
        return os.environ["CLAUDE_PROJECT_DIR"]
    r = subprocess.run(["git", "-C", HERE, "rev-parse", "--path-format=absolute", "--git-common-dir"],
                       capture_output=True, text=True)
    return os.path.dirname(r.stdout.strip()) if r.returncode == 0 else os.path.dirname(HERE)


def pin_path(root, slot):
    return os.path.join(root, "rig", "slot-start", str(slot))


def stale_sources(root):
    """-> None if the play binary is built and newer than its sources, else why not."""
    binary = os.environ.get("PLAY_BIN") or os.path.join(root, "target", "release", "play")
    if not os.path.isfile(binary):
        return "the play binary is not built (%s): ./scripts/cargo.sh build --release -p play" % binary
    built = os.path.getmtime(binary)
    try:
        with open(binary + ".d", encoding="utf-8") as f:  # cargo's own list of its sources
            text = f.read().split(": ", 1)[1].strip()
        sources = [s.replace("\0", " ") for s in text.replace("\\ ", "\0").split()]
    except (OSError, IndexError):
        sources = glob.glob(os.path.join(root, "crates", "*", "src", "**", "*.rs"), recursive=True)
    sources.append(os.path.join(root, "Cargo.lock"))
    newer = [s for s in sources if os.path.exists(s) and os.path.getmtime(s) > built]
    if newer:
        return ("the play binary is older than %d of its sources (e.g. %s): "
                "./scripts/cargo.sh build --release -p play" % (len(newer), newer[0]))
    return None


def look(slot):
    """-> (state, word, log): word is playing | reserved | finished | stopped | idle."""
    state = ws.load_state(slot)
    ready = state.get("ready") or {}
    logs = ws.slot_logs(slot)
    log = max((p for _, _, p in logs), key=os.path.getmtime, default=None)
    wrote = os.path.getmtime(log) if log else 0
    done = [w for w in state["walks"].values() if w.get("done")]
    done.sort(key=lambda w: w["done"]["at"])
    last_done = done[-1]["done"]["at"] if done else 0
    now = time.time()
    if ready and ready["at"] > max(wrote, last_done):
        return state, ("reserved" if now - ready["at"] < IDLE else "idle"), None
    if log and wrote > last_done + 2:
        with open(log, encoding="utf-8", errors="replace") as f:
            ended = f.read().rstrip().rsplit("\n", 2)[-2:]
        if any(l.endswith(" SERVER END") for l in ended):
            return state, "stopped", log
        return state, ("playing" if now - wrote < IDLE else "stopped"), log
    return state, ("finished" if done else "idle"), log


def latest_done(state):
    """This round's newest finished walk (after the last `ready`), or None."""
    since = (state.get("ready") or {}).get("at", 0)
    done = [w for w in state["walks"].values() if w.get("done") and w["done"]["at"] >= since]
    return max(done, key=lambda w: w["done"]["at"], default=None)


def played_of(log):
    try:
        st = ws.load_module("walk-status")
        return st.mmss(st.status(log)[0])
    except (OSError, ValueError):
        return "?"


def status():
    for slot in SLOTS:
        state, word, log = look(slot)
        walk = latest_done(state)
        if word == "playing":
            line = "playing %s" % played_of(log)
        elif word == "finished" and walk:
            d = walk["done"]
            line = "finished %s, audit %s, %s" % ("MET" if d["met"] else "NOT MET", d["audit"], d["report"])
        elif word == "stopped":
            line = "stopped at %s with no report (walks.py finish %d <transcript>): %s" % (played_of(log), slot, log)
        elif word == "reserved":
            line = "ready, no tester yet"
        else:
            line = "idle"
        print("slot %d: %s" % (slot, line))
    return 0


def ready(args, root, force, stale_ok):
    if len(args) not in (1, 2, 4):
        sys.stderr.write(__doc__)
        return 2
    scenario, classes = args[0], args[1:] or ["champion"]
    classes = (classes * 3)[:3]
    busy = ["slot %d is %s%s" % (s, w, " (%s)" % log if log else "")
            for s in SLOTS for _, w, log in [look(s)] if w in ("playing", "reserved")]
    if busy and not force:
        print("not ready: " + "; ".join(busy))
        return 1
    why = stale_sources(root)
    if why and not stale_ok:
        print("not ready: " + why)
        return 1
    os.makedirs(os.path.join(root, "rig", "slot-start"), exist_ok=True)
    for slot in SLOTS:
        with open(pin_path(root, slot), "w", encoding="utf-8") as f:
            f.write(scenario + "\n")
        state = ws.load_state(slot)
        state["ready"] = {"at": time.time(), "scenario": scenario}
        ws.save_state(slot, state)
    print("ready (%s). Send these three Agent calls in ONE message:" % root)
    for slot, cls in zip(SLOTS, classes):
        print('  subagent_type="blind-playtester-%d" prompt="start %s %s"' % (slot, scenario, cls))
    return 0


def collect(dest, root):
    os.makedirs(dest, exist_ok=True)
    for slot in SLOTS:
        state, word, _ = look(slot)
        if word in ("playing", "reserved", "stopped"):
            print("slot %d: not collected (%s); left pinned" % (slot, word))
            continue
        walk = latest_done(state)
        if walk:
            d = walk["done"]
            # again, from the whole transcript: a report written at hand-back may be a line short
            if d.get("transcript") and os.path.exists(d["transcript"]):
                errors = []
                if "**Rig error**" in open(d["report"], encoding="utf-8").read():
                    errors = ["the hook recorded an error at the time: see %s" % d["report"]]
                if not errors:
                    d = ws.finalize(slot, walk.get("log"), d["transcript"], d.get("message"), walk["resumes"])
                    walk["done"] = d
                    ws.save_state(slot, state)
            base = os.path.join(dest, "slot%d-%s-%s" % (slot, d["scenario"],
                                                         ws.run_name(slot, walk.get("log")).split("-", 1)[1]))
            shutil.copyfile(d["report"], base + "-report.md")
            shutil.copyfile(d["words"], base + "-tester.txt")
            print("slot %d: %s, audit %s -> %s-report.md" % (slot, "MET" if d["met"] else "NOT MET", d["audit"], base))
        else:
            print("slot %d: no finished walk" % slot)
        if os.path.isfile(pin_path(root, slot)):
            os.remove(pin_path(root, slot))
    return 0


def finish(slot, transcript):
    transcript = os.path.abspath(os.path.expanduser(transcript))
    first, last = ws.span(transcript)
    if first is None:
        print("finish: cannot read %s" % transcript)
        return 2
    agent = os.path.basename(transcript)[len("agent-"):-len(".jsonl")]
    log = ws.find_log(slot, since=first, until=last)
    state = ws.load_state(slot)
    key = "%s|%s" % (os.path.basename(log) if log else "nolog", agent)
    walk = state["walks"].setdefault(key, {"agent": agent, "log": log, "resumes": 0})
    walk["resumes"] = walk["resumes"] or ws.resumes_in(transcript)
    errors = [] if log else ["no run log from this walk for slot %d" % slot]
    d = walk["done"] = ws.finalize(slot, log, transcript, None, walk["resumes"], errors)
    ws.save_state(slot, state)
    print("slot %d: %s, audit %s, %s" % (slot, "MET" if d["met"] else "NOT MET", d["audit"], d["report"]))
    if not d["met"] and log and walk["resumes"] < ws.MAX_RESUMES:
        st = ws.load_module("walk-status")
        print("To carry on, send the same tester this and nothing else, then finish again:")
        print(st.neutral_message(st.status(log)[0]))
    return 0


def main(argv):
    opts = {"--force": False, "--stale-ok": False}
    root, args, i = None, [], 0
    while i < len(argv):
        if argv[i] in opts:
            opts[argv[i]] = True
        elif argv[i] == "--root" and i + 1 < len(argv):
            i += 1
            root = argv[i]
        else:
            args.append(argv[i])
        i += 1
    cmd, rest = (args[0], args[1:]) if args else ("", [])
    if cmd == "ready":
        return ready(rest, server_root(root), opts["--force"], opts["--stale-ok"])
    if cmd == "status" and not rest:
        return status()
    if cmd == "collect" and len(rest) == 1:
        return collect(rest[0], server_root(root))
    if cmd == "finish" and len(rest) == 2 and rest[0] in ("1", "2", "3"):
        return finish(int(rest[0]), rest[1])
    sys.stderr.write(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
