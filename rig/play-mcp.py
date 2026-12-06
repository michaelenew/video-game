#!/usr/bin/env python3
"""play-mcp.py: a minimal MCP stdio server giving a blind tester ONE tool.

The tool is `command(line)`: it sends one line to the `play` text game and
returns the reply. If the reply names a .png the game wrote (an `eye`
picture), that picture is returned too, as MCP image content.

Usage:   play-mcp.py [PLAY_BIN] [play args...]
         (if env PLAY_BIN is set, every argument is a play argument)
Env:     PLAY_BIN      path to the play binary (default: argv[1])
         PLAY_LOG      session log file (timestamped record of every call/reply);
                       a directory (or a path ending in /) gets one file per run
         PLAY_TIMEOUT  seconds to wait for one reply (default 120)
         PLAY_CWD      working directory for the game (default: ours)
Python 3 standard library only. Wire format: newline-delimited JSON-RPC 2.0.
"""
import base64, json, os, queue, re, subprocess, sys, threading, time

TIMEOUT = float(os.environ.get("PLAY_TIMEOUT", "120"))
LOGPATH = os.environ.get("PLAY_LOG")
if LOGPATH and (LOGPATH.endswith("/") or os.path.isdir(LOGPATH)):
    # a directory: one file per server process, so concurrent testers never mix
    LOGPATH = os.path.join(LOGPATH, "play-%s-%d.log" % (time.strftime("%Y%m%dT%H%M%S", time.gmtime()), os.getpid()))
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


def log(kind, text):
    global _logf
    if not LOGPATH:
        return
    try:
        if _logf is None:
            os.makedirs(os.path.dirname(os.path.abspath(LOGPATH)), exist_ok=True)
            _logf = open(LOGPATH, "a", encoding="utf-8")
        _logf.write("%s %s\n" % (now(), kind))
        for l in str(text).splitlines() or [""]:
            _logf.write("    " + l + "\n")
        _logf.flush()
    except OSError:
        pass


class Play:
    """The game process: one line in, lines out until a lone `.`."""

    def __init__(self, argv):
        self.proc = subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=subprocess.STDOUT, text=True, bufsize=1,
                                     cwd=os.environ.get("PLAY_CWD") or None)
        self.q = queue.Queue()
        threading.Thread(target=self._pump, daemon=True).start()
        self.greeting = None
        self.greeted = False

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


def main():
    argv = sys.argv[1:]
    binpath = os.environ.get("PLAY_BIN")
    if not binpath:
        if not argv:
            sys.stderr.write("play-mcp: set PLAY_BIN or pass the play binary as argv[1]\n")
            return 2
        binpath, argv = argv[0], argv[1:]
    shots = None
    for i, a in enumerate(argv):
        if a == "--shots" and i + 1 < len(argv):
            shots = argv[i + 1]
        elif a.startswith("--shots="):
            shots = a.split("=", 1)[1]
    base_dirs = [d for d in (shots, os.environ.get("PLAY_CWD"), os.getcwd(),
                             os.path.dirname(os.path.abspath(binpath))) if d]
    play = None
    log("SERVER START", "bin=%s args=%s" % (binpath, argv))

    def send(obj):
        sys.stdout.write(json.dumps(obj) + "\n")
        sys.stdout.flush()

    def err(id_, code, msg):
        send({"jsonrpc": "2.0", "id": id_, "error": {"code": code, "message": msg}})

    for raw in sys.stdin:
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
            line = "; ".join(p.strip() for p in line.splitlines() if p.strip())
            try:
                if play is None:
                    play = Play([binpath] + argv)
                log("CALL", line)
                rep, bad = play.send(line)
            except OSError as e:
                rep, bad = "[rig: cannot start the game: %s]" % e, True
            log("REPLY", rep)
            content = [{"type": "text", "text": rep}]
            for path, data in find_images(rep, base_dirs):
                content.append({"type": "image", "data": base64.b64encode(data).decode(),
                                "mimeType": "image/png"})
                log("IMAGE", "%s (%d bytes)" % (path, len(data)))
            send({"jsonrpc": "2.0", "id": id_, "result": {"content": content, "isError": bad}})
        else:
            err(id_, -32601, "method not found: %s" % method)
    if play and play.proc.poll() is None:
        play.proc.terminate()
    log("SERVER END", "")
    return 0


if __name__ == "__main__":
    sys.exit(main())
