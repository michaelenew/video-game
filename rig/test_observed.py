"""The actual MCP server and a temporary line game. Never playtest evidence."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

GAME = r'''#!/usr/bin/env python3
import sys
from pathlib import Path
shots = Path(sys.argv[sys.argv.index('--shots')+1])
side = Path(sys.argv[sys.argv.index('--lure-log')+1])
print('hello\n.', flush=True)
f = 0
for raw in sys.stdin:
    if raw.startswith('start'):
        print('t=0 Recruit hp100/100 @0,0 y0 look 0/0')
        print('lure seen: secret')
        side.write_text('f0 lure seen: unknown to player\npassed walk=14s lines=5\n')
    elif raw.startswith('step'):
        if f == 0:
            print('  ev f123 a creature moved')
        f += 360
        print(f't={f} Recruit hp100/100 @2,3 y0 look 0/0')
    elif raw.startswith('eye'):
        path = shots / 'eye-0001.png'
        path.write_bytes(b'\x89PNG\r\n\x1a\nfixture')
        print(path)
    else:
        print('fixture')
    print('.', flush=True)
'''


class Observed(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.rig = self.root / "rig"
        self.rig.mkdir()
        for file in ["walks.py", "walk-status.py", "walk-report.py", "play-mcp.py",
                     "observed.py", "blind-playtester.body.md"]:
            shutil.copy(Path(__file__).parent / file, self.rig / file)
        binary = self.root / "play"
        binary.write_text(GAME)
        binary.chmod(0o700)
        self.logs = self.root / "logs"
        self.env = dict(os.environ, PLAY_BIN=str(binary), BLIND_LOGS=str(self.logs),
                        BLIND_PROJECTS=str(self.root), PLAY_TIMEOUT="5")
        self.call("walks.py", "ready", "underfall", "recruit", "--hands", "--root", self.root)
        self.commands = "help\nstart underfall recruit\neye\n"
        self.end = ":report\nREPORT\n1. What I did, in order\nframe 360: fixture\nframe 123: a creature moved\n:end\n"

    def call(self, *args, input="", ok=True):
        proc = subprocess.run([sys.executable, *args], env=self.env, cwd=self.rig, text=True,
                              input=input, capture_output=True, timeout=12)
        self.assertEqual(proc.returncode == 0, ok, proc.stderr + proc.stdout[-400:])
        return proc.stdout if ok else proc.stderr

    def run_walk(self):
        return self.call("observed.py", "run", "1",
                         input=self.commands + "step 360\n" * 100 + self.end)

    def collect(self, ok=True):
        return self.call("observed.py", "collect", "1", self.root / "results", ok=ok)

    def test_round(self):
        visible = self.run_walk()
        self.assertNotIn("passed walk=", visible)
        self.assertNotIn("secret", visible)
        self.assertNotIn("unknown to player", visible)
        body = Path(self.collect().strip()).read_text()
        self.assertIn("isolation and outside tools were not audited", body)
        self.assertIn("unknown to player", body)
        self.assertIn("103 exchanges", body)
        self.assertIn("frame 360: fixture", body)
        self.assertIn("already used", self.call("observed.py", "run", "1", ok=False))

    def test_short_walk_cannot_be_collected(self):
        err = self.call("observed.py", "run", "1", input=self.commands + ":report\n", ok=False)
        self.assertIn("interrupted", err)
        self.collect(ok=False)

    def test_resume_same_game(self):
        visible = self.call("observed.py", "run", "1",
                            input=self.commands + "step 360\nstart wrong\n:report\n" + "step 360\n"*99 + self.end)
        self.assertIn("you have played 0:06 of at least 10:00", visible)
        self.collect()

    def test_changed_evidence(self):
        self.run_walk()
        transcript, = self.logs.glob("*/exchange.jsonl")
        original = transcript.read_text()
        rows = original.splitlines()
        record = json.loads(rows[0])
        rows[0] = json.dumps(dict(record, reply="spoiler\n" + record["reply"]))
        transcript.write_text("\n".join(rows))
        self.assertIn("reply mismatch", self.collect(False))
        transcript.write_text(original)
        words = transcript.parent / "tester.txt"
        words.write_text("REPORT\nframe 201: no such frame")
        self.assertIn("unobserved frame", self.collect(False))
        image, = self.logs.glob("*/shots/*.png")
        image.write_bytes(b"substitution")
        self.assertIn("image mismatch", self.collect(False))

    def test_bad_side_record_and_timeout(self):
        self.run_walk()
        log, = self.logs.glob("slot1-*.log")
        original = log.read_text()
        log.write_text(original.replace("passed walk=14s", "passed walk=15s", 1))
        self.assertIn("side channel mismatch", self.collect(False))
        log.write_text(original)
        transcript, = self.logs.glob("*/exchange.jsonl")
        rows = transcript.read_text().splitlines()
        record = json.loads(rows[3])
        rows[3] = json.dumps(dict(record, reply="[rig: no reply within 120s]\n"))
        transcript.write_text("\n".join(rows))
        self.assertIn("game timed out", self.collect(False))
