#!/usr/bin/env python3
"""walk-stop.py: hold a blind tester to the session minimum, then write its report.

Usage (as a hook, from the tester's agent file): walk-stop.py <slot>   < hook JSON

It runs on the tester's SubagentStop, and on PreToolUse of SubagentHandback (where a
report is handed back, the hand-back is the real end of the run). If the run is short of
walk-status's minimum it blocks with walk-status's neutral message and nothing else, at
most MAX_RESUMES times per run. On letting go it audits the transcript, runs
walk-report and writes slotN-<run>-report.md and slotN-<run>-tester.txt beside the logs.

It never traps: any error lets the tester stop and is written into the report. It acts
only on `blind-playtester-<slot>`. It exits 0 always, and prints only when it blocks.
`walks.py finish` calls the same `finalize`. Python 3 standard library only.
BLIND_LOGS overrides the log directory (tests).
"""
import calendar, glob, importlib.util, json, os, re, subprocess, sys, time, traceback

sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))
MAX_RESUMES = 5    # per run log and agent
MAX_PER_AGENT = 10  # a tester that keeps starting new runs still gets out
SLACK = 5.0        # seconds of clock slack between a transcript and a log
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


LOGNAME = re.compile(r"^slot\d+-(\d{8}T\d{6})-(?:run)?(\d+)\.log$")


def slot_logs(slot):
    """The slot's run logs, oldest first, as (start epoch, run number, path)."""
    out = []
    for p in glob.glob(os.path.join(logdir(), "slot%d-*.log" % slot)):
        m = LOGNAME.match(os.path.basename(p))
        if m:
            out.append((calendar.timegm(time.strptime(m.group(1), "%Y%m%dT%H%M%S")), int(m.group(2)), p))
    return sorted(out)


def find_log(slot, since=None, until=None):
    """The last run log written to after `since` and begun before `until` (epochs)."""
    found = [p for t, _, p in slot_logs(slot)
             if (since is None or os.path.getmtime(p) >= since - SLACK)
             and (until is None or t <= until + SLACK)]
    return found[-1] if found else None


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
    """(first, last) epoch the transcript records, or (None, None)."""
    ts = [t for t in (epoch(d.get("timestamp")) for d in records(transcript)) if t is not None]
    return (min(ts), max(ts)) if ts else (None, None)


def final_message(transcript):
    """The report the tester handed back, else its last text."""
    handed, said = None, None
    for d in records(transcript):
        if d.get("type") != "assistant":
            continue
        content = (d.get("message") or {}).get("content")
        for b in content if isinstance(content, list) else []:
            if not isinstance(b, dict):
                continue
            if b.get("type") == "tool_use" and b.get("name") == "SubagentHandback":
                handed = (b.get("input") or {}).get("message") or handed
            elif b.get("type") == "text" and b.get("text", "").strip():
                said = b["text"]
    return handed or said


def resumes_in(transcript):
    """How often a lead resumed this tester by hand."""
    return sum(1 for d in records(transcript)
               if d.get("type") == "user" and NOT_OVER in json.dumps(d.get("message")))


# ---- letting go ------------------------------------------------------------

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


def finalize(slot, log, transcript, message, resumes, errors=()):
    """Audit, report, write both files. -> dict for the state file. Records its own
    failures in the report rather than raising (only a report it cannot write raises)."""
    errors = list(errors)
    name = run_name(slot, log)
    os.makedirs(logdir(), exist_ok=True)
    words = os.path.join(logdir(), name + "-tester.txt")
    report = os.path.join(logdir(), name + "-report.md")
    message = message or final_message(transcript)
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
            "transcript": transcript, "scenario": scenario, "message": message}


# ---- the hook --------------------------------------------------------------

def agent_transcript(data):
    path = data.get("agent_transcript_path")
    main = data.get("transcript_path") or ""
    if not path and main.endswith(".jsonl") and data.get("agent_id"):
        path = os.path.join(main[:-len(".jsonl")], "subagents", "agent-%s.jsonl" % data["agent_id"])
    return os.path.expanduser(path) if path else None


def decide(slot, data):
    """-> the JSON to print (a block), or None (let the tester stop)."""
    if data.get("agent_type") != "blind-playtester-%d" % slot:
        return None
    event = data.get("hook_event_name")
    handing = event == "PreToolUse"
    if handing:
        if data.get("tool_name") != "SubagentHandback":
            return None
    elif event not in ("SubagentStop", "Stop"):
        return None

    log, transcript, message, resumes = None, None, None, 0
    try:
        transcript = agent_transcript(data)
        if handing:
            message = (data.get("tool_input") or {}).get("message")
        agent = str(data.get("agent_id"))
        state = load_state(slot)
        log = find_log(slot, since=span(transcript)[0])
        if log is None:
            raise ValueError("no run log from this walk for slot %d in %s" % (slot, logdir()))
        key = "%s|%s" % (os.path.basename(log), agent)
        walk = state["walks"].setdefault(key, {"agent": agent, "log": log, "resumes": 0})
        total = sum(w.get("resumes", 0) for w in state["walks"].values() if w.get("agent") == agent)
        done = walk.get("done")
        if done:
            message = message or done.get("message")
        else:
            played, _, met = measure(log)
            if not met and walk["resumes"] < MAX_RESUMES and total < MAX_PER_AGENT:
                walk["resumes"] += 1
                save_state(slot, state)  # counted before blocking: no count, no block
                text = load_module("walk-status").neutral_message(played)
                if handing:
                    return {"hookSpecificOutput": {"hookEventName": "PreToolUse",
                                                   "permissionDecision": "deny",
                                                   "permissionDecisionReason": text}}
                return {"decision": "block", "reason": text}
        resumes = total
        walk["done"] = finalize(slot, log, transcript, message, resumes)
        save_state(slot, state)
    except Exception:
        try:
            done = finalize(slot, log, transcript, message, resumes,
                            ["walk-stop: " + traceback.format_exc()])
            state = load_state(slot)
            agent = str(data.get("agent_id"))
            key = "%s|%s" % (os.path.basename(log) if log else "nolog", agent)
            state["walks"].setdefault(key, {"agent": agent, "log": log, "resumes": resumes})["done"] = done
            save_state(slot, state)
        except Exception:
            pass
    return None


def main(argv):
    try:
        slot = int(argv[0])
        out = decide(slot, json.load(sys.stdin))
        if out:
            print(json.dumps(out))
    except BaseException:
        pass  # never trap a tester, never say anything to it
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
