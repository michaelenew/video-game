#!/usr/bin/env python3
"""play-mcp.py: a minimal MCP stdio server giving a blind tester ONE tool.

The tool is `command(line)`: it sends one line to the `play` text game and
returns the reply. If the reply names a .png the game wrote (an `eye`
picture), that picture is returned too, as MCP image content.

Usage:   play-mcp.py [play args...]
         Declared in the project's .mcp.json as servers `play1`..`play3` (PLAY_SLOT=N). It starts at once and
         touches nothing: the game is launched on the FIRST tool call, one game
         process per server process (so a fresh tester session is a fresh game;
         the game's own `start <scenario>` resets the world within a session).
         A walk runs a PINNED copy of the binary: when the game is launched (the first
         call, or a `restart`, or a `start` that finds a newer binary) the current
         binary is copied atomically to slotN-play.bin beside the run logs (play.bin
         without a slot) and that copy is run. A rebuild on disk does NOT relaunch the
         game mid-walk. A new build is picked up only at the next `start` (a new walk:
         the game is relaunched from a fresh copy, and the reply says so) or at the
         tool-level line `restart` (exactly), which relaunches and replies with the
         greeting. A rebuild still under way is waited for at those points, never
         copied half-written.
         If the binary is missing, that call starts `cargo build --release -p play`
         detached (log: target/play-build.log; the cloud session-start hook starts
         it too), waits up to ~40 s, and if not ready replies (not an error) that the
         game is still being built so the tester sends the same command again.
         Self-reload: if this script's own file changes (the branch was updated mid-session),
         the next tools/call stops the game and re-execs the new code on the same pipes;
         that reply starts with the "play tool was updated" line.
Env:     PLAY_BIN      path to the play binary (default: <repo>/target/release/play)
         PLAY_LOG      session log file (timestamped record of every call/reply);
                       a directory (or a path ending in /) gets one file per run
         PLAY_SLOT     slot number N: the log is slotN-<time>-<pid>.log
         PLAY_TIMEOUT  seconds to wait for one reply (default 120)
         PLAY_SIGHT    scene | picture | both | round | text: passed to the game as `--sight $PLAY_SIGHT`
                       (unset: the game's default, text); the first record of each run log
         PLAY_CWD      working directory for the game (default: ours)
Python 3 standard library only. Wire format: newline-delimited JSON-RPC 2.0.
"""
import base64, json, os, queue, re, shutil, stat, subprocess, sys, tempfile, threading, time

TIMEOUT = float(os.environ.get("PLAY_TIMEOUT", "120"))
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LOGPATH = os.environ.get("PLAY_LOG") or "/tmp/blind-logs/"
LOGDIR = None  # set when LOGPATH is a directory: then every run gets its own file
_slot = os.environ.get("PLAY_SLOT")
if LOGPATH and (LOGPATH.endswith("/") or os.path.isdir(LOGPATH)):
    # a directory: one file per RUN (a `start`, a `restart`, a relaunch), so concurrent
    # testers never mix and a second walk on a slot never appends to the first.
    # PLAY_SLOT=N names it slotN-<time>-runK.log (one tester per slot, see rig/README.md)
    LOGDIR = LOGPATH
    LOGPATH = None
def pinned():
    """The scenario this slot is pinned to, or None. Read at every call: the file
    rig/slot-start/<PLAY_SLOT> (a runner rewrites it per run, no restart) wins over the
    PLAY_START environment variable (fixed at launch)."""
    if _slot:
        try:
            with open(os.path.join(ROOT, "rig", "slot-start", _slot), encoding="utf-8") as f:
                v = f.read().strip()
            if v:
                return v
        except OSError:
            pass
    return (os.environ.get("PLAY_START") or "").strip() or None


def screen():
    """Is this slot's walk in screen-only mode? (rig/slot-start/<PLAY_SLOT>.screen, written by
    `walks.py ready --screen`.) The game is then run with `--sight screen`, whatever PLAY_SIGHT says."""
    return bool(_slot) and os.path.isfile(os.path.join(ROOT, "rig", "slot-start", _slot + ".screen"))


def way_none():
    """Does this slot's marker say `way=none` (`walks.py ready --screen --way none`)? The game is then
    run with `--way none`: no lit stakes, banners or way-back marks, in the game or the tester's picture."""
    path = os.path.join(ROOT, "rig", "slot-start", (_slot or "") + ".screen")
    try:
        return bool(_slot) and "way=none" in open(path, encoding="utf-8").read()
    except OSError:
        return False


def sight_now():
    return "screen" if screen() else SIGHT


def hands():
    """Is this slot's walk in hands mode? (rig/slot-start/<PLAY_SLOT>.hands, written by
    `walks.py ready --hands`.) The game is then run with `--hands`."""
    return bool(_slot) and os.path.isfile(os.path.join(ROOT, "rig", "slot-start", _slot + ".hands"))


def kept_reply(line):
    """`save` from a tester: the rig keeps every walk itself, and a path a tester
    makes up is only somewhere on the machine it should not be writing."""
    words = line.split()
    if words and words[0] == "save":
        return "saved: your play is kept for you; nothing more to do. Carry on playing.", False
    return None


def pin_words(pin):
    return pin if len(pin.split()) > 1 else pin + " <class>"


def pin_reply(pin, line, play):
    """What a pinned slot says to `list`, or to a `start` of another scenario; None = pass on."""
    words = line.split()
    if words and words[0] in ("list", "ls"):
        rep, bad = play.send(line)
        classes = [l for l in rep.split("\n") if l.startswith("classes:")]
        return "\n".join(["scenario: %s (this slot plays only this one: `start %s`)" % (pin.split()[0], pin_words(pin))]
                          + classes), bad
    if pin_refuses(pin, line):
        return ("error pinned: this slot plays only `start %s`." % pin_words(pin)), True
    return None


SIGHT = os.environ.get("PLAY_SIGHT") or ""  # scene | picture | both | round | text; empty = the game's default
SERVER_VERSION = "0.1.0"
SUPPORTED = ["2025-06-18", "2025-03-26", "2024-11-05"]

TOOL = {
    "name": "command",
    "description": "Send one command line to the game and get its reply. "
                   "Send `help` first.",
    "inputSchema": {
        "type": "object",
        "properties": {"line": {"type": "string",
                                "description": "One command line, as typed to the game."}},
        "required": ["line"],
    },
}


def now():
    t = time.time()
    return time.strftime("%Y-%m-%dT%H:%M:%S", time.gmtime(t)) + ".%03dZ" % (int(t * 1000) % 1000)


_logf = None
_run = 0              # K of the current slotN-<time>-runK.log
_run_started = False  # has the current file seen a `start`?


def new_run():
    """Close the current log file; the next record opens a fresh run file. A file that
    has seen no `start` yet (a tester's `help`) is carried on, not split."""
    global _logf, _run_started, LOGPATH
    if LOGDIR is None or not _run_started:
        return
    if _logf is not None:
        _logf.close()
    _logf, LOGPATH, _run_started = None, None, False


def _mark_started():
    global _run_started
    _run_started = True


def _open_path():
    global _run
    if LOGPATH is None and LOGDIR is not None:
        _run += 1
        return os.path.join(LOGDIR, "%s-%s-run%d.log" % (
            "slot" + _slot if _slot else "play", time.strftime("%Y%m%dT%H%M%S", time.gmtime()), _run))
    return LOGPATH


def log(kind, text):
    global _logf, LOGPATH
    if not LOGPATH and LOGDIR is None:
        return
    try:
        if _logf is None:
            LOGPATH = _open_path()
            os.makedirs(os.path.dirname(os.path.abspath(LOGPATH)), exist_ok=True)
            _logf = open(LOGPATH, "a", encoding="utf-8")
            # the first line of every run log names the sight mode (walk-report.py reads it)
            _logf.write("%s SIGHT\n    %s\n" % (now(), sight_now() or "text"))
            if hands():
                _logf.write("%s HANDS\n    on\n" % now())
        _logf.write("%s %s\n" % (now(), kind))
        for l in str(text).splitlines() or [""]:
            _logf.write("    " + l + "\n")
        _logf.flush()
    except OSError:
        pass


class Play:
    """The game process: one line in, lines out until a lone `.`."""

    def __init__(self, argv):
        # The side channel: the game appends what a tester must never read (which cue
        # it has reached or seen) to this file, never to a reply. We read it after each
        # reply, put it in the run log, and say nothing of it to the tester.
        fd, self.side_path = tempfile.mkstemp(prefix="play-side-", suffix=".txt")
        os.close(fd)
        self.side_at = 0
        argv = list(argv) + ["--lure-log", self.side_path]
        self.proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.STDOUT, text=True, bufsize=1,
                                     cwd=os.environ.get("PLAY_CWD") or None)
        self.q = queue.Queue()
        threading.Thread(target=self._pump, daemon=True).start()
        self.greeting = None
        self.greeted = False

    def side(self):
        """New side-channel lines since the last call."""
        try:
            with open(self.side_path, encoding="utf-8", errors="replace") as f:
                f.seek(self.side_at)
                data = f.read()
                self.side_at += len(data.encode("utf-8"))
        except OSError:
            return []
        return [l for l in data.splitlines() if l.strip()]

    def _pump(self):
        for l in self.proc.stdout:
            self.q.put(l.rstrip("\n"))
        self.q.put(None)  # EOF

    def reply(self):
        out = []
        end = time.time() + TIMEOUT
        while True:
            left = end - time.time()
            if left <= 0:
                out.append("[rig: no reply within %ds]" % TIMEOUT)
                return "\n".join(out), True
            try:
                l = self.q.get(timeout=left)
            except queue.Empty:
                continue
            if l is None:
                out.append("[rig: the game has ended]")
                return "\n".join(out), True
            if l == ".":
                return "\n".join(out), False
            out.append(l)

    def send(self, line):
        if self.greeting is None:
            self.greeting, _ = self.reply()
            log("GREETING", self.greeting)
        try:
            self.proc.stdin.write(line + "\n")
            self.proc.stdin.flush()
        except (BrokenPipeError, OSError):
            return "[rig: the game has ended]", True
        rep, bad = self.reply()
        if not self.greeted:
            self.greeted = True
            rep = self.greeting + "\n" + rep
        return rep, bad


# What a tester must never read, whatever the game printed: belt and braces over the
# side channel (the game no longer prints either).
LURE_LINE = re.compile(r"^\s*lure (reached|seen):")
LURE_WOKE = re.compile(r'^\s*woke:.*ev="?lure\b')
MIN_FRAMES = 36000  # 10:00 at 60 frames a second
FRAME = re.compile(r"\bt=(\d+)")


def strip_lures(text):
    return "\n".join(l for l in text.split("\n") if not LURE_LINE.match(l) and not LURE_WOKE.match(l))


def mmss(frames):
    s = max(0, frames) // 60
    return "%d:%02d" % (s // 60, s % 60)


def time_line(frames):
    return "[session time %s -- the session runs at least 10:00]" % mmss(frames)


PNG = re.compile(r"(\S+\.png)")


def find_images(text, base_dirs):
    imgs = []
    for m in PNG.finditer(text):
        p = m.group(1).strip("`'\"()[],;:")
        cands = [p] if os.path.isabs(p) else [os.path.join(b, p) for b in base_dirs]
        for cand in cands:
            if os.path.isfile(cand):
                try:
                    with open(cand, "rb") as f:
                        data = f.read()
                except OSError:
                    continue
                if data[:8] == b"\x89PNG\r\n\x1a\n":
                    imgs.append((cand, data))
                    break
    return imgs


BUILD_CMD = ["cargo", "build", "--release", "-p", "play"]
BUILD_WAIT = float(os.environ.get("PLAY_BUILD_WAIT", "40"))
STILL_BUILDING = "[rig: the game is still being built -- send the same command again in a minute]"


def build_running():
    """Is a `cargo build --release -p play` alive (ours, or the session-start hook's)?"""
    try:
        r = subprocess.run(["pgrep", "-f", "cargo build --release -p play"],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        return r.returncode == 0
    except OSError:
        return False


PICKED_UP = "[rig: a newer build of the game was picked up -- this walk runs it]"


UPDATED = "[rig: the play tool was updated -- a fresh game was started; send start again]"


def stamp(binpath):
    """(mtime_ns, size) of the binary, or None."""
    try:
        st = os.stat(binpath)
        return (st.st_mtime_ns, st.st_size)
    except OSError:
        return None


def pinned_bin():
    """Where this slot's pinned copy of the binary lives: beside the run logs."""
    if LOGDIR:
        d = LOGDIR
    elif LOGPATH:
        d = os.path.dirname(os.path.abspath(LOGPATH))
    else:
        d = tempfile.gettempdir()
    return os.path.join(d, ("slot%s-play.bin" % _slot) if _slot else "play.bin")


def pin_binary(binpath):
    """Copy the binary to this slot's pinned file (a temp file, then rename: a
    running copy keeps its own inode). Returns (pinned path, stamp of the source)."""
    src = stamp(binpath)
    dst = pinned_bin()
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    tmp = "%s.%d.tmp" % (dst, os.getpid())
    shutil.copyfile(binpath, tmp)
    shutil.copymode(binpath, tmp)
    os.replace(tmp, dst)
    return dst, src


def pin_refuses(pin, line):
    """Is this a `start` of anything but the pin? A pin that names the class as well
    (`underfall novice`) is kept word for word: `start underfall top novice` is another
    walk (a climb's walker went to the roof that way, 2026-12-24). A pin that is only a
    scenario takes any one class."""
    want = (pin or "").split()
    for part in line.split(";") if want else []:
        words = part.split()
        if len(words) > 1 and words[0] == "start":
            said = words[1:]
            if said != want if len(want) > 1 else (said[0] != want[0] or len(said) > 2):
                return True
    return False


SELF = os.path.abspath(__file__)


def stop(play):
    if play and play.proc.poll() is None:
        play.proc.terminate()
        try:
            play.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            play.proc.kill()
            play.proc.wait()


def wait_rebuild(binpath):
    """A rebuild is under way over an existing binary: wait (up to BUILD_WAIT) for
    cargo to finish. Returns an error reply or None."""
    end = time.time() + BUILD_WAIT
    while build_running():
        if time.time() >= end:
            log("BUILD", "still rebuilding after %ds" % BUILD_WAIT)
            return STILL_BUILDING
        time.sleep(1)
    return None


def ensure_binary(binpath):
    """Return (note, error): wait up to BUILD_WAIT s for a missing binary, starting
    the build (detached, so it outlives this call) if none runs. Never blocks past
    the tool-call timeout: if not ready, error is STILL_BUILDING (a plain reply)."""
    if os.path.isfile(binpath) and os.access(binpath, os.X_OK) and not build_running():
        return "", None
    if os.path.isfile(binpath) and os.access(binpath, os.X_OK):
        return "", None  # a rebuild is under way; the existing binary is good enough
    if not build_running():
        log("BUILD", "play binary missing at %s; starting cargo build --release -p play" % binpath)
        try:
            os.makedirs(os.path.join(ROOT, "target"), exist_ok=True)
            lf = open(os.path.join(ROOT, "target", "play-build.log"), "ab")
            subprocess.Popen(["nice", "-n", "10"] + BUILD_CMD, cwd=ROOT, stdin=subprocess.DEVNULL,
                             stdout=lf, stderr=subprocess.STDOUT, start_new_session=True)
        except OSError as e:
            return "", "[rig: the game is not built and cargo could not run: %s]" % e
    end = time.time() + BUILD_WAIT
    while time.time() < end:
        if os.path.isfile(binpath) and os.access(binpath, os.X_OK) and not build_running():
            return "[rig: the game was not built yet; it has been built now]\n", None
        if not build_running() and not os.path.isfile(binpath):
            time.sleep(1)  # let a just-spawned build show up in pgrep
            if not build_running() and not os.path.isfile(binpath):
                tail = ""
                try:
                    with open(os.path.join(ROOT, "target", "play-build.log"), errors="replace") as f:
                        tail = "\n".join(f.read().splitlines()[-15:])
                except OSError:
                    pass
                return "", "[rig: building the game failed]\n" + tail
        time.sleep(1)
    log("BUILD", "still building after %ds" % BUILD_WAIT)
    return "", STILL_BUILDING


SELF_STAMP = stamp(SELF)  # what this process started from


def main():
    argv = sys.argv[1:]
    binpath = os.environ.get("PLAY_BIN") or os.path.join(ROOT, "target", "release", "play")
    shots = None
    for i, a in enumerate(argv):
        if a == "--shots" and i + 1 < len(argv):
            shots = argv[i + 1]
        elif a.startswith("--shots="):
            shots = a.split("=", 1)[1]
    base_dirs = [d for d in (shots, os.environ.get("PLAY_CWD"), os.getcwd(),
                             os.path.dirname(os.path.abspath(binpath))) if d]
    if shots:
        try:
            os.makedirs(shots, exist_ok=True)
        except OSError:
            pass
    play = None
    launched = None
    launched_hands = False
    launched_sight = None
    base = None   # the frame of this run's `start` reply
    played = 0     # frames played since it, summed forward
    last = None   # the latest frame seen
    log("SERVER START", "bin=%s args=%s" % (binpath, argv))

    def send(obj):
        sys.stdout.write(json.dumps(obj) + "\n")
        sys.stdout.flush()

    def err(id_, code, msg):
        send({"jsonrpc": "2.0", "id": id_, "error": {"code": code, "message": msg}})

    # Self-reload: this process is started once per session, so a branch updated after
    # that leaves it running old code. Before handling a tools/call, if our own file
    # changed, stop the game and exec the new code on the same pipes; the request
    # travels in PLAY_MCP_PENDING and is handled first by the new process (the
    # handshake was already done, and we never gate on `initialize`).
    reloaded = os.environ.pop("PLAY_MCP_REEXEC", None) is not None
    pending_req = os.environ.pop("PLAY_MCP_PENDING", None)
    pending_note = (UPDATED + "\n") if reloaded else ""

    def requests():
        if pending_req:
            yield pending_req
        for r in sys.stdin:
            yield r

    for raw in requests():
        raw = raw.strip()
        if not raw:
            continue
        try:
            msg = json.loads(raw)
        except ValueError:
            err(None, -32700, "parse error")
            continue
        method, id_, params = msg.get("method"), msg.get("id"), msg.get("params") or {}
        if method is None or id_ is None:  # a response, or a notification
            continue
        if method == "initialize":
            want = params.get("protocolVersion")
            send({"jsonrpc": "2.0", "id": id_, "result": {
                "protocolVersion": want if want in SUPPORTED else SUPPORTED[0],
                "capabilities": {"tools": {"listChanged": False}},
                "serverInfo": {"name": "play", "version": SERVER_VERSION}}})
        elif method == "ping":
            send({"jsonrpc": "2.0", "id": id_, "result": {}})
        elif method == "tools/list":
            send({"jsonrpc": "2.0", "id": id_, "result": {"tools": [TOOL]}})
        elif method == "tools/call":
            if params.get("name") != "command":
                err(id_, -32602, "unknown tool")
                continue
            line = (params.get("arguments") or {}).get("line")
            if not isinstance(line, str):
                err(id_, -32602, "`line` must be a string")
                continue
            if stamp(SELF) != SELF_STAMP:
                log("RELOAD", "%s changed (%s -> %s); stopping the game and re-executing" % (
                    SELF, SELF_STAMP, stamp(SELF)))
                stop(play)
                os.environ["PLAY_MCP_REEXEC"] = "1"
                os.environ["PLAY_MCP_PENDING"] = raw
                sys.stdout.flush()
                try:
                    os.execv(sys.executable, [sys.executable] + sys.argv)
                except OSError as e:
                    log("RELOAD", "exec failed: %s" % e)
                    os.environ.pop("PLAY_MCP_REEXEC", None)
                    os.environ.pop("PLAY_MCP_PENDING", None)
                    play = None
            line = "; ".join(p.strip() for p in line.splitlines() if p.strip())
            note = pending_note
            pending_note = ""
            try:
                restart = line == "restart"
                is_start = re.match(r"start\b", line) is not None
                # A new walk (`start`) or `restart` picks up a newer binary; a walk in
                # progress never does. A `start` the pin refuses is no new walk.
                newer = stamp(binpath)
                newer = newer is not None and newer != launched
                switched = hands() != launched_hands or sight_now() != launched_sight
                if play is not None and (restart or (is_start and (newer or switched))) \
                        and not pin_refuses(pinned(), line):
                    if build_running():
                        berr = wait_rebuild(binpath)
                        if berr:
                            log("REPLY", berr)
                            send({"jsonrpc": "2.0", "id": id_, "result": {
                                "content": [{"type": "text", "text": berr}], "isError": False}})
                            continue
                    if newer:
                        note = PICKED_UP + "\n" + note
                    new_run()
                    log("RELAUNCH", "%s: stopping the old game (binary %s -> %s)" % (
                        "restart" if restart else "start", launched, stamp(binpath)))
                    stop(play)
                    play = None
                if play is None:
                    n2, berr = ensure_binary(binpath)
                    note += n2
                    if berr:
                        log("REPLY", berr)
                        send({"jsonrpc": "2.0", "id": id_, "result": {
                            "content": [{"type": "text", "text": berr}],
                            "isError": berr != STILL_BUILDING}})
                        continue
                    exe, launched = pin_binary(binpath)
                    launched_hands = hands()
                    launched_sight = sight_now()
                    # the run log's first SIGHT record is written when the log opens, which can be before
                    # `walks.py ready --screen` wrote its marker: name the mode the game is actually launched in.
                    log("SIGHT", launched_sight or "text")
                    if way_none():
                        log("WAY", "none")
                    play = Play([exe] + (["--sight", launched_sight] if launched_sight else [])
                                + (["--hands"] if launched_hands else [])
                                + (["--way", "none"] if way_none() else []) + argv)
                    if restart:
                        log("CALL", line)
                        play.greeting, bad = play.reply()
                        log("GREETING", play.greeting)
                        play.greeted = True
                        rep = note + play.greeting
                        line = None
                if line is not None:
                    pin = pinned()
                    pinned_rep = kept_reply(line) or (pin_reply(pin, line, play) if pin else None)
                    if pinned_rep is not None:
                        log("CALL", line)
                        rep, bad = pinned_rep
                        line = None
                if line is not None:
                    if is_start:
                        new_run()
                    log("CALL", line)
                    if is_start:
                        _mark_started()
                    if is_start:
                        base = last = None
                        played = 0
                    rep, bad = play.send(line)
                    rep = note + rep
                    frames = [int(m.group(1)) for m in FRAME.finditer(rep)]
                    if frames:
                        if is_start and base is None:
                            base = last = frames[0]
                        # summed forward: a `fork` rewinds the clock, not the session
                        if base is not None:
                            played += max(0, frames[-1] - last)
                        last = frames[-1]
            except OSError as e:
                rep, bad = "[rig: cannot start the game: %s]" % e, True
            side = play.side() if play is not None else []
            # the run log keeps the cue lines (same text, frame from the reply's t=);
            # the tester's reply never does.
            log("REPLY", rep + ("\n" + "\n".join(re.sub(r"^f\d+ ", "", l) for l in side) if side else ""))
            for l in side:
                log("SIDE", l)
            rep = strip_lures(rep)
            rep += "\n" + time_line(played)
            content = [{"type": "text", "text": rep}]
            for path, data in find_images(rep, base_dirs):
                content.append({"type": "image", "data": base64.b64encode(data).decode(),
                                "mimeType": "image/png"})
                log("IMAGE", "%s (%d bytes)" % (path, len(data)))
            send({"jsonrpc": "2.0", "id": id_, "result": {"content": content, "isError": bad}})
        else:
            err(id_, -32601, "method not found: %s" % method)
    stop(play)
    log("SERVER END", "")
    return 0


if __name__ == "__main__":
    sys.exit(main())
