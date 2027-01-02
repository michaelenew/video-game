#!/usr/bin/env python3
"""walks.py: a lead's one command for a round of blind walks (see rig/README.md).

  walks.py ready <scenario> [class [class class]]   slots free? game built? pin, print prompts
  walks.py status                                   one line a slot; audits and reports returned walks
  walks.py collect <dir>                            the same, then copy reports and words, unpin
  walks.py finish <slot> <transcript.jsonl>         by hand, audit and report one walk

`status` and `collect` find each slot's tester transcript themselves: the newest
`blind-playtester-N` under ~/.claude/projects (BLIND_PROJECTS overrides) that began after
`ready`. A walk short of walk-status's minimum prints the neutral message and the agent
id to resume, at most MAX_RESUMES times. Reports are written beside the run logs
(/tmp/blind-logs; BLIND_LOGS overrides).

`ready` takes --force (take a slot that looks busy), --stale-ok (run an older build) and
--hands (the jumps are the tester's own: `hop`; no `climb`, and `go` only walks).
--root names the checkout the play servers run from (found from the running servers
otherwise). Python 3 standard library only.
"""
import calendar, glob, importlib.util, json, os, re, shutil, subprocess, sys, time

sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))
SLOTS = (1, 2, 3)
IDLE = 600          # seconds of silence after which a walk is not in progress
MAX_RESUMES = 5
SLACK = 5.0         # seconds of clock slack between a transcript and a log
MARKER = r"^lure (reached|seen): "
NOT_OVER = "The session is not over: you have played"


def logdir():
    return os.environ.get("BLIND_LOGS") or "/tmp/blind-logs"


def load_module(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), os.path.join(HERE, name + ".py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


# ---- the slot's state file and logs ---------------------------------------

def state_path(slot):
    return os.path.join(logdir(), "slot%d-state.json" % slot)


def load_state(slot):
    try:
        with open(state_path(slot), encoding="utf-8") as f:
            state = json.load(f)
    except FileNotFoundError:
        state = {}
    except ValueError:
        os.replace(state_path(slot), state_path(slot) + ".bad")  # the next walk starts clean
        raise
    state.setdefault("walks", {})
    return state


def save_state(slot, state):
    os.makedirs(logdir(), exist_ok=True)
    tmp = "%s.%d.tmp" % (state_path(slot), os.getpid())
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(state, f, indent=1)
    os.replace(tmp, state_path(slot))


def has_call(path):
    """A log with no CALL in it (a server's own startup lines) is not a walk."""
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return any(l.rstrip("\n").endswith("Z CALL") for l in f)
    except OSError:
        return False


LOGNAME = re.compile(r"^slot\d+-(\d{8}T\d{6})-(?:run)?(\d+)\.log$")


def slot_logs(slot):
    """The slot's run logs, oldest first, as (start epoch, run number, path)."""
    out = []
    for p in glob.glob(os.path.join(logdir(), "slot%d-*.log" % slot)):
        m = LOGNAME.match(os.path.basename(p))
        if m and has_call(p):
            out.append((calendar.timegm(time.strptime(m.group(1), "%Y%m%dT%H%M%S")), int(m.group(2)), p))
    return sorted(out)


def started_at(log):
    """When the run in this log was started (epoch of its first `start` call), or None."""
    try:
        with open(log, encoding="utf-8", errors="replace") as f:
            m = re.search(r"^(\S+)Z CALL\n    \s*start\b", f.read(), re.M)
    except OSError:
        return None
    return epoch(m.group(1)) if m else None


def find_log(slot, since=None, until=None):
    """The log of the walk a tester played between `since` and `until` (epochs): of the runs
    STARTED in that time, the one played longest. When a log was last written says nothing: a
    tester's first `help` goes into the log of the run before its own."""
    found = []
    for _, _, p in slot_logs(slot):
        t = started_at(p)
        if t is not None and (since is None or t >= since - SLACK) and (until is None or t <= until + SLACK):
            found.append(p)
    # A tester may start again (a last look at another start, say): the walk is the run it
    # played longest, and of equals the last.
    return max(reversed(found), key=frames_of, default=None)


def frames_of(log):
    try:
        return load_module("walk-status").status(log)[0]
    except (OSError, ValueError):
        return 0


def run_name(slot, log):
    if not log:
        return "slot%d-nolog-%s" % (slot, time.strftime("%Y%m%dT%H%M%S", time.gmtime()))
    return os.path.basename(log)[:-len(".log")]


# ---- the transcript --------------------------------------------------------

def records(transcript):
    out = []
    try:
        with open(transcript, encoding="utf-8", errors="replace") as f:
            for line in f:
                try:
                    d = json.loads(line)
                except ValueError:
                    continue
                if isinstance(d, dict):
                    out.append(d)
    except (OSError, TypeError):
        pass
    return out


def epoch(stamp):
    try:
        return calendar.timegm(time.strptime(stamp[:19], "%Y-%m-%dT%H:%M:%S"))
    except (TypeError, ValueError):
        return None


def span(transcript):
    """(first, last) epoch the transcript records from its prompt on, or (None, None).
    What the harness copies in ahead of the prompt keeps an older time of its own."""
    recs = records(transcript)
    first = next((i for i, d in enumerate(recs) if d.get("type") == "user"), 0)
    ts = [t for t in (epoch(d.get("timestamp")) for d in recs[first:]) if t is not None]
    return (min(ts), max(ts)) if ts else (None, None)


def message_text(d):
    """The text of a message sent to the agent (not a tool's result), else ""."""
    a = d.get("attachment") or {}
    if d.get("type") == "attachment" and a.get("type") == "queued_command":
        return str(a.get("prompt") or "")
    if d.get("type") != "user":
        return ""
    c = (d.get("message") or {}).get("content")
    if isinstance(c, list):
        return "\n".join(b.get("text", "") for b in c if isinstance(b, dict) and b.get("type") == "text")
    return c if isinstance(c, str) else ""


def blocks(d):
    c = (d.get("message") or {}).get("content")
    return [b for b in c if isinstance(b, dict)] if isinstance(c, list) else []


def final_message(transcript):
    """The report the tester last handed back, else its last text. A resume starts over."""
    handed, said = None, None
    for d in records(transcript):
        if NOT_OVER in message_text(d):
            handed, said = None, None
        if d.get("type") != "assistant":
            continue
        for b in blocks(d):
            if b.get("type") == "tool_use" and b.get("name") == "SubagentHandback":
                handed = (b.get("input") or {}).get("message") or handed
            elif b.get("type") == "text" and b.get("text", "").strip():
                said = b["text"]
    return handed or said


def resumes_in(transcript):
    """How often the lead resumed this tester (one message may be recorded twice)."""
    return len({(message_text(d).strip(), str(d.get("timestamp"))[:16])
                for d in records(transcript) if NOT_OVER in message_text(d)})


def returned(transcript):
    """Has the tester handed back or ended, rather than still playing? Judged by the
    last thing said on either side; a resume after a hand-back counts as playing."""
    handbacks, back = set(), False
    for d in records(transcript):
        kind = d.get("type")
        if kind == "assistant":
            for b in blocks(d):
                if b.get("type") == "tool_use" and b.get("name") == "SubagentHandback":
                    handbacks.add(b.get("id"))
            stop = (d.get("message") or {}).get("stop_reason")
            back = stop in ("end_turn", "stop_sequence") and not any(b.get("type") == "tool_use" for b in blocks(d))
        elif kind == "user":
            results = {b.get("tool_use_id") for b in blocks(d) if b.get("type") == "tool_result"}
            back = bool(results & handbacks) or "[Request interrupted" in message_text(d)
        elif message_text(d):
            back = False
    return back


def testers(slot):
    """The slot's tester transcripts as (began, path), oldest first."""
    root = os.environ.get("BLIND_PROJECTS") or os.path.expanduser("~/.claude/projects")
    out = []
    for meta in glob.glob(os.path.join(root, "*", "*", "subagents", "agent-*.meta.json")):
        try:
            with open(meta, encoding="utf-8") as f:
                kind = json.load(f).get("agentType")
        except (OSError, ValueError, AttributeError):
            continue
        if kind == "blind-playtester-%d" % slot:
            path = meta[:-len(".meta.json")] + ".jsonl"
            began = span(path)[0]
            if began is not None:
                out.append((began, path))
    return sorted(out)


def agent_id(transcript):
    return os.path.basename(transcript)[len("agent-"):-len(".jsonl")]


# ---- a walk that has ended -------------------------------------------------

def measure(log):
    """-> (played frames, ended, met). Raises on a log it cannot make sense of."""
    ws = load_module("walk-status")
    with open(log, encoding="utf-8", errors="replace") as f:
        if not any(ws.HEAD.match(l.rstrip("\n")) for l in f):
            raise ValueError("no records in %s: not a play log" % log)
    played, ended = ws.status(log)
    return played, ended, bool(ended) or played >= ws.MIN_FRAMES


def scenario_of(log):
    try:
        with open(log, encoding="utf-8", errors="replace") as f:
            found = re.findall(r"^    \s*start\s+(\S+)[ \t]*(\S*)", f.read(), re.M)
        return "-".join(x for x in found[-1] if x) if found else "unstarted"
    except (OSError, TypeError):
        return "unstarted"


def finalize(slot, log, transcript, resumes, errors=()):
    """Audit, report, write both files. -> dict for the state file. Records its own
    failures in the report rather than raising (only a report it cannot write raises)."""
    errors = list(errors)
    name = run_name(slot, log)
    os.makedirs(logdir(), exist_ok=True)
    words = os.path.join(logdir(), name + "-tester.txt")
    report = os.path.join(logdir(), name + "-report.md")
    message = final_message(transcript)
    if not message:
        errors.append("no final message from the tester was found")
    with open(words, "w", encoding="utf-8") as f:
        f.write((message or "") + "\n")

    verdict, audit_out = "UNKNOWN", "(not run)"
    if transcript and os.path.exists(transcript):
        try:
            r = subprocess.run([sys.executable, os.path.join(HERE, "audit-transcript.py"), transcript],
                               capture_output=True, text=True, timeout=60)
            verdict = {0: "PASS", 1: "FAIL"}.get(r.returncode, "UNKNOWN")
            audit_out = r.stdout + r.stderr
        except Exception as e:
            errors.append("audit: %r" % e)
    else:
        errors.append("audit: no transcript at %s" % transcript)

    scenario = scenario_of(log)
    met, played_text, body = False, "no play log", "(no walk report)"
    if log:
        try:
            played, ended, met = measure(log)
            ws = load_module("walk-status")
            played_text = "played %s of at least 10:00%s" % (ws.mmss(played),
                                                             "; ended (%s)" % ended if ended else "")
        except Exception as e:
            played_text = "log unreadable"
            errors.append("status: %r" % e)
        try:
            argv = [sys.executable, os.path.join(HERE, "walk-report.py"), log, "--report", words,
                    "--marker", MARKER, "--title", "slot %d: %s" % (slot, scenario)]
            if transcript and os.path.exists(transcript):
                argv += ["--transcript", transcript]
            r = subprocess.run(argv, capture_output=True, text=True, timeout=60)
            if r.returncode:
                errors.append("walk-report exit %d: %s" % (r.returncode, r.stderr.strip()[-800:]))
            body = r.stdout or body
        except Exception as e:
            errors.append("walk-report: %r" % e)

    head = ["# slot %d: %s (%s)" % (slot, scenario, name), "",
            "- **Audit**: %s" % verdict,
            "- **Resumes**: %d" % resumes,
            "- **Minimum**: %s (%s)" % ("MET" if met else "NOT MET", played_text)]
    head += ["- **Rig error**: %s" % e.strip().replace("\n", " | ") for e in errors]
    head += ["- Log: `%s`" % log, "- Transcript: `%s`" % transcript, ""]
    with open(report, "w", encoding="utf-8") as f:
        f.write("\n".join(head) + "\n" + body.rstrip() + "\n\n## Audit output\n\n```\n"
                + audit_out.rstrip() + "\n```\n")
    return {"at": time.time(), "met": met, "audit": verdict, "report": report, "words": words,
            "transcript": transcript, "scenario": scenario}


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


def hands_path(root, slot):
    """Beside the pin: this slot's walk judges hops, so play-mcp.py passes `--hands`."""
    return pin_path(root, slot) + ".hands"


def screen_path(root, slot):
    """Beside the pin: this slot's walk is screen-only, so play-mcp.py passes `--sight screen`."""
    return pin_path(root, slot) + ".screen"


def unpin(root, slot):
    for p in (pin_path(root, slot), hands_path(root, slot), screen_path(root, slot)):
        if os.path.isfile(p):
            os.remove(p)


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


def finish_walk(slot, state, transcript):
    """Audit and report a returned tester's walk, once per return. -> the walk's entry."""
    first, last = span(transcript)
    agent = agent_id(transcript)
    mark = os.path.getsize(transcript)  # it only grows; a clock second can hold two returns
    walk = state["walks"].get(agent)
    if walk and walk.get("mark") == mark and os.path.exists(walk["done"]["report"]):
        return walk
    log = find_log(slot, since=first, until=last)
    resumes = resumes_in(transcript)
    errors = [] if log else ["no run log from this walk for slot %d" % slot]
    done = finalize(slot, log, transcript, resumes, errors)
    walk = state["walks"][agent] = {"agent": agent, "log": log, "resumes": resumes, "mark": mark, "done": done}
    save_state(slot, state)
    return walk


def look(slot):
    """-> (state, word, log, transcript). word: playing | returned | reserved | stopped |
    idle. A tester that began after `ready` and has returned is audited and reported here."""
    state = load_state(slot)
    ready_at = (state.get("ready") or {}).get("at")
    all_testers = testers(slot)
    mine = [p for began, p in all_testers if ready_at is not None and began >= ready_at - SLACK]
    logs = slot_logs(slot)
    log = max((p for _, _, p in logs), key=os.path.getmtime, default=None)
    wrote = os.path.getmtime(log) if log else 0
    now = time.time()
    if mine:
        t = mine[-1]
        if returned(t):
            finish_walk(slot, state, t)
            return state, "returned", log, t
        quiet = now - max(wrote, os.path.getmtime(t))
        return state, ("playing" if quiet < IDLE else "stopped"), log, t
    # no tester of this round: go by the log, unless the newest tester ever has accounted for it
    covered = bool(all_testers) and returned(all_testers[-1][1]) and wrote <= span(all_testers[-1][1])[1] + SLACK
    covered = covered or any(w.get("done") and wrote <= w["done"]["at"] for w in state["walks"].values())
    if log and not covered and now - wrote < IDLE:
        with open(log, encoding="utf-8", errors="replace") as f:
            tail = f.read().rstrip().split("\n")[-2:]
        if not any(l.endswith(" SERVER END") for l in tail):
            return state, "playing", log, None
    if ready_at and ready_at > wrote and now - ready_at < IDLE:
        return state, "reserved", log, None
    return state, "idle", log, None


def latest_done(state):
    """This round's newest finished walk (after the last `ready`), or None."""
    since = (state.get("ready") or {}).get("at", 0)
    done = [w for w in state["walks"].values() if w.get("done") and w["done"]["at"] >= since]
    return max(done, key=lambda w: w["done"]["at"], default=None)


def played_of(log):
    try:
        st = load_module("walk-status")
        return st.mmss(st.status(log)[0])
    except (OSError, ValueError, TypeError):
        return "0:00"


def resume_lines(walk):
    """What to send, and to whom, when a returned tester stopped short."""
    d = walk["done"]
    if d["met"] or not walk.get("log") or walk["resumes"] >= MAX_RESUMES:
        return []
    st = load_module("walk-status")
    try:
        text = st.neutral_message(st.status(walk["log"])[0])
    except OSError:
        return []
    return ["  resume agent %s with exactly this, then run status again:" % walk["agent"], "  " + text]


def status():
    for slot in SLOTS:
        state, word, log, _ = look(slot)
        walk = latest_done(state)
        more = []
        if word == "playing":
            line = "playing %s" % played_of(log)
        elif word == "stopped":
            line = "stopped at %s and never returned (walks.py finish %d <transcript>)" % (played_of(log), slot)
        elif walk:
            d = walk["done"]
            line = "finished %s, audit %s, %s" % ("MET" if d["met"] else "NOT MET", d["audit"], d["report"])
            more = resume_lines(walk)
        elif word == "reserved":
            line = "ready, no tester yet"
        else:
            line = "idle"
        print("\n".join(["slot %d: %s" % (slot, line)] + more))
    return 0


def head_commit(root):
    try:
        r = subprocess.run(["git", "-C", root, "rev-parse", "HEAD"], capture_output=True, text=True, timeout=20)
        return r.stdout.strip() or None
    except (OSError, subprocess.SubprocessError):
        return None


def ready(args, root, force, stale_ok, hands=False, screen=False, way=None):
    if len(args) not in (1, 2, 4):
        sys.stderr.write(__doc__)
        return 2
    scenario, classes = args[0], args[1:] or ["champion"]
    classes = (classes * 3)[:3]
    busy = ["slot %d is %s%s" % (s, w, " (%s)" % log if log else "")
            for s in SLOTS for _, w, log, _ in [look(s)] if w in ("playing", "reserved")]
    if busy and not force:
        print("not ready: " + "; ".join(busy))
        return 1
    why = stale_sources(root)
    if why and not stale_ok:
        print("not ready: " + why)
        return 1
    os.makedirs(os.path.join(root, "rig", "slot-start"), exist_ok=True)
    for slot, cls in zip(SLOTS, classes):
        with open(pin_path(root, slot), "w", encoding="utf-8") as f:
            f.write("%s %s\n" % (scenario, cls))
        if hands:
            with open(hands_path(root, slot), "w", encoding="utf-8") as f:
                f.write("on\n")
        elif os.path.isfile(hands_path(root, slot)):
            os.remove(hands_path(root, slot))
        if screen:
            with open(screen_path(root, slot), "w", encoding="utf-8") as f:
                # `way=none`: the game is run with `--way none` (no lit way), and the picture draws none.
                f.write("on" + (" way=%s" % way if way else "") + "\n")
        elif os.path.isfile(screen_path(root, slot)):
            os.remove(screen_path(root, slot))
        state = load_state(slot)
        state["ready"] = {"at": time.time(), "scenario": scenario, "commit": head_commit(root)}
        save_state(slot, state)
    print("ready (%s)%s. Send these three Agent calls in ONE message:" % (root, (", hands mode" if hands else "") + (", screen-only mode" if screen else "") + (", way %s" % way if way else "")))
    for slot, cls in zip(SLOTS, classes):
        print('  subagent_type="blind-playtester-%d" prompt="start %s %s"' % (slot, scenario, cls))
    return 0


def keep_build(slot, walk, base, state):
    """Keep what `tell exchange --tape` and rig/walk-tape.py need to replay this walk later: the pinned
    binary (the slot's next walk overwrites slotN-play.bin) in <logs>/keep/, and a note of the commit
    the round was made ready at. The blind walk's tape only replays on the same build."""
    try:
        logs = logdir()
        src = os.path.join(logs, "slot%d-play.bin" % slot)
        name = os.path.basename(base) + "-play.bin"
        kept = ""
        if os.path.isfile(src):
            os.makedirs(os.path.join(logs, "keep"), exist_ok=True)
            kept = os.path.join(logs, "keep", name)
            shutil.copyfile(src, kept)
            os.chmod(kept, 0o755)
        commit = (state.get("ready") or {}).get("commit") or "unknown (made ready before this note existed)"
        with open(base + "-build.txt", "w", encoding="utf-8") as f:
            f.write("commit at ready: %s\npinned play binary kept at: %s\nreplay with: python3 rig/walk-tape.py <run log> --bin <that binary>, "
                    "then `tell exchange --tape` from the same commit\n" % (commit, kept or "(none found)"))
    except OSError as e:
        print("  (could not keep the walk's build: %s)" % e)


def collect(dest, root):
    os.makedirs(dest, exist_ok=True)
    seen = {slot: look(slot) for slot in SLOTS}
    ran = any(word == "returned" for _, word, _, _ in seen.values())
    for slot in SLOTS:
        state, word, _, _ = seen[slot]
        if word == "reserved" and ran:  # the round used fewer testers than slots
            state.pop("ready", None)
            save_state(slot, state)
            unpin(root, slot)
            print("slot %d: no tester was sent; released" % slot)
            continue
        if word in ("playing", "reserved", "stopped"):
            print("slot %d: not collected (%s); left pinned" % (slot, word))
            continue
        walk = latest_done(state)
        more = []
        if walk:
            d = walk["done"]
            base = os.path.join(dest, "slot%d-%s-%s" % (slot, d["scenario"],
                                                         run_name(slot, walk.get("log")).split("-", 1)[1]))
            shutil.copyfile(d["report"], base + "-report.md")
            keep_build(slot, walk, base, state)
            shutil.copyfile(d["words"], base + "-tester.txt")
            print("slot %d: %s, audit %s -> %s-report.md" % (slot, "MET" if d["met"] else "NOT MET", d["audit"], base))
            more = resume_lines(walk)
        else:
            print("slot %d: no finished walk" % slot)
        if more:
            print("\n".join(more))  # stays pinned for the resume
        else:
            unpin(root, slot)
    return 0


def finish(slot, transcript):
    transcript = os.path.abspath(os.path.expanduser(transcript))
    if span(transcript)[0] is None:
        print("finish: cannot read %s" % transcript)
        return 2
    state = load_state(slot)
    state["walks"].pop(agent_id(transcript), None)  # by hand always writes afresh
    walk = finish_walk(slot, state, transcript)
    d = walk["done"]
    print("slot %d: %s, audit %s, %s" % (slot, "MET" if d["met"] else "NOT MET", d["audit"], d["report"]))
    for line in resume_lines(walk):
        print(line)
    return 0


def main(argv):
    opts = {"--force": False, "--stale-ok": False, "--hands": False, "--screen": False}
    root, args, i, way = None, [], 0, None
    while i < len(argv):
        if argv[i] in opts:
            opts[argv[i]] = True
        elif argv[i] == "--way" and i + 1 < len(argv) and argv[i + 1] in ("none", "stakes"):
            i += 1
            way = argv[i] if argv[i] != "stakes" else None
        elif argv[i] == "--root" and i + 1 < len(argv):
            i += 1
            root = argv[i]
        else:
            args.append(argv[i])
        i += 1
    cmd, rest = (args[0], args[1:]) if args else ("", [])
    if cmd == "ready":
        return ready(rest, server_root(root), opts["--force"], opts["--stale-ok"], opts["--hands"], opts["--screen"], way)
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
