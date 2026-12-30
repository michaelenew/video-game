#!/usr/bin/env python3
"""Observed walks through a pinned play MCP on a terminal.

No claim of agent isolation. This records the terminal exchange, including
the printed brief, and compares it with the game server's independent log.
Run walks.py ready first. See README.md for the two operating modes.
"""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

sys.dont_write_bytecode = True
import walks

HERE = Path(__file__).resolve().parent
SERVER = walks.load_module("play-mcp")
STATUS = walks.load_module("walk-status")
REPORT = walks.load_module("walk-report")
LABEL = "Observed play only. Agent isolation and outside tools were not audited."
END = ":end"


def require(ok, why):
    if not ok:
        raise ValueError(why)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def exchange(proc, number, method, params):
    request = dict(jsonrpc="2.0", id=number, method=method, params=params)
    proc.stdin.write(json.dumps(request) + "\n")
    proc.stdin.flush()
    response = json.loads(proc.stdout.readline())
    require(response.get("id") == number and "result" in response, "MCP exchange failed")
    return response["result"]


def play(proc, line, number):
    result = exchange(proc, number, "tools/call", dict(name="command", arguments={"line": line}))
    text, *images = result["content"]
    require(text["type"] == "text", "no game text")
    hashes = []
    for item in images:
        require(item["type"] == "image" and item["mimeType"] == "image/png", "unexpected MCP result")
        hashes.append(digest(base64.b64decode(item["data"], validate=True)))
    return {"command": line, "reply": text["text"], "images": hashes}


def assess(log, calls):
    """Use the same frame clock and ending rules as the agent rig."""
    frames, ended, met = walks.measure(log)
    if not met:
        return STATUS.neutral_message(frames)
    if not ended and calls < 100:
        return "The brief also asks for at least a hundred commands."
    return None


def logs(slot, since):
    return [Path(p) for t, _, p in walks.slot_logs(slot) if t >= int(since)]


def current(slot):
    ready = walks.load_state(slot).get("ready")
    require(ready, "use walks.py ready first")
    pin = Path(walks.pin_path(HERE.parent, slot)).read_text().strip()
    require(pin.split()[0] == ready["scenario"], "slot pin does not match this round")
    token = f"slot{slot}-observed-{int(ready['at']*1000000)}"
    return ready["at"], pin, Path(walks.logdir()).resolve() / token


def launch(slot):
    since, pin, dest = current(slot)
    require(not logs(slot, since), "slot already used in this round")
    why = walks.stale_sources(HERE.parent)
    require(not why, why)
    dest.mkdir()  # exactly one adapter can claim this reservation
    binary = Path(os.environ.get("PLAY_BIN", HERE.parent / "target/release/play"))
    (dest / "build.txt").write_text(digest(binary.read_bytes()))
    shots = dest / "shots"
    env = dict(os.environ, PLAY_SLOT=str(slot), PLAY_SIGHT="both",
               PLAY_LOG=str(dest.parent) + "/", PLAY_CWD=str(HERE.parent))
    brief = (HERE / "blind-playtester.body.md").read_text() + "\nstart " + pin
    (dest / "brief.txt").write_text(brief)
    print(brief, flush=True)
    with subprocess.Popen([sys.executable, str(HERE / "play-mcp.py"), "--shots", str(shots)],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=env) as proc:
        try:
            exchange(proc, 0, "initialize", {"protocolVersion": SERVER.SUPPORTED[0]})
            inventory = exchange(proc, 1, "tools/list", {})
            require(inventory == {"tools": [SERVER.TOOL]}, "unexpected MCP inventory")
            (dest / "server.json").write_text(json.dumps(inventory))
            with (dest / "exchange.jsonl").open("x") as output:
                run(proc, slot, since, dest, output)
        finally:
            proc.stdin.close()
            proc.wait(timeout=20)


def run(proc, slot, since, dest, output):
    resumes = calls = 0
    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        if line == ":report":
            runs = logs(slot, since)
            require(runs, "no game run")
            log = max(reversed(runs), key=walks.frames_of)
            issue = assess(log, len(REPORT.walk(REPORT.parse(log))))
            if issue:
                if resumes >= walks.MAX_RESUMES:
                    raise ValueError("minimum not met after all resumes")
                resumes += 1
                print(issue, flush=True)
                continue
            print("Enter your report. Finish with :end on its own line.", flush=True)
            lines = []
            for part in sys.stdin:
                if part.strip() == END:
                    require(lines and lines[0].strip() == "REPORT", "expected REPORT")
                    (dest / "tester.txt").write_text("".join(lines))
                    return
                lines.append(part)
            break
        calls += 1
        result = play(proc, line, calls + 1)
        output.write(json.dumps(result) + "\n")
        output.flush()
        print(result["reply"], flush=True)
        check_transport(result)
    raise ValueError("walk interrupted before report")


def check_transport(record):
    # MCP has no game-side request IDs. A late response after a timeout
    # can otherwise be mistaken for the answer to the next command.
    require(not re.search(r"^\[rig: no reply within \d+s\]$", record["reply"], re.M),
            "game timed out, later replies cannot be attributed to commands")


def visible_entries(entries):
    # The server appends its side channel to REPLY for walk-report and
    # also logs each line separately. Verify that exact suffix first.
    clean = []
    for i, e in enumerate(entries):
        if e["kind"] == "REPLY":
            side = []
            for j in range(i + 1, len(entries)):
                following = entries[j]
                if following["kind"] != "SIDE":
                    break
                side.append(re.sub(r"^f\d+ ", "", following["text"]))
            if side:
                suffix = "\n" + "\n".join(side)
                require(e["text"].endswith(suffix), "side channel mismatch")
                e = dict(e, text=e["text"][:-len(suffix)])
        clean.append(e)
    return clean


def check_exchange(entries, records, shots):
    """Compare terminal text (without server-only lures) and every returned image."""
    steps = REPORT.walk(visible_entries(entries))
    require(len(steps) == sum(e["kind"] == "CALL" for e in entries) == len(records),
            "unpaired game calls")
    elapsed = 0
    last = None
    for step, record in zip(steps, records):
        check_transport(record)
        require(step["cmd"] == record["command"], "command mismatch")
        expected = SERVER.strip_lures(step["reply"]).rstrip()
        visible, _, timer = record["reply"].rpartition("\n")
        ticks = [int(f) for f in SERVER.FRAME.findall(expected)]
        if re.match(r"start\b", step["cmd"]) and not expected.startswith("error pinned:"):
            elapsed = 0
            last = ticks[0] if ticks else None
        if ticks and last is not None:
            elapsed += max(0, ticks[-1] - last)
            last = ticks[-1]
        require(timer == SERVER.time_line(elapsed) and expected == visible.rstrip(), "reply mismatch")
    actual = []
    for e in entries:
        if e["kind"] == "REPLY":
            actual.append([])
        if e["kind"] == "IMAGE":
            path = Path(e["text"].rsplit(" (", 1)[0]).resolve()
            require(path.parent == shots.resolve(), "unexpected image location")
            actual[-1].append(digest(path.read_bytes()))
    require(actual == [row["images"] for row in records], "image mismatch")


def collect(slot, out):
    since, pin, dest = current(slot)
    require((dest / "brief.txt").read_text() ==
            (HERE / "blind-playtester.body.md").read_text() + "\nstart " + pin, "brief mismatch")
    require(json.loads((dest / "server.json").read_text()) == {"tools": [SERVER.TOOL]},
            "MCP inventory mismatch")
    build = (dest / "build.txt").read_text()
    require(build == digest((dest.parent / f"slot{slot}-play.bin").read_bytes()),
            "binary changed during walk")
    words = dest / "tester.txt"
    records = [json.loads(line) for line in (dest / "exchange.jsonl").read_text().splitlines()]
    require(records and records[0]["command"] == "help", "missing initial help")
    runs = logs(slot, since)
    require(runs, "no log")
    entries = [e for p in runs for e in REPORT.parse(p)]
    require(entries[-1]["kind"] == "SERVER END", "server did not close cleanly")
    check_exchange(entries, records, dest / "shots")
    log = max(reversed(runs), key=walks.frames_of)
    steps = REPORT.walk(REPORT.parse(log))
    require(any(step["cmd"] == "start " + pin for step in steps), "missing pinned start")
    issue = assess(log, len(steps))
    require(not issue, issue)
    frames = {int(f) for row in records for f in SERVER.FRAME.findall(row["reply"])}
    # Events can occur between two observation frames.
    frames.update(int(f) for row in records for f in
                  re.findall(r"^[ \t]*ev f(\d+)\b", row["reply"], re.M))
    cites = {int(f) for f in re.findall(r"\bframe\s+(\d+)", words.read_text(), re.I)}
    require(cites and cites <= frames, "missing or unobserved frame citation")
    body = subprocess.check_output([sys.executable, str(HERE / "walk-report.py"), str(log),
                                    "--report", str(words), "--marker", walks.MARKER], text=True)
    out.mkdir(parents=True, exist_ok=True)
    result = out / (log.stem + "-observed.md")
    result.write_text(f"# {LABEL}\n\n{len(records)} exchanges matched across {len(runs)} runs. "
                      f"Judge the words against the actions.\n\nPlay SHA256 {build}\n\n{body}\n\n{words.read_text()}")
    print(result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["run", "collect"])
    parser.add_argument("slot", type=int, choices=walks.SLOTS)
    parser.add_argument("out", type=Path, nargs="?")
    args = parser.parse_args()
    try:
        if args.action == "run" and args.out is None:
            launch(args.slot)
        elif args.action == "collect" and args.out:
            collect(args.slot, args.out)
        else:
            parser.error("only collect takes an output directory")
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        sys.exit(f"observed walk incomplete: {exc}")
