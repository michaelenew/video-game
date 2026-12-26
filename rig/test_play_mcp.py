import json, os, stat, subprocess, sys, tempfile, time, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SERVER = os.path.join(HERE, "play-mcp.py")
PICKED_UP_TEXT = "[rig: a newer build of the game was picked up -- this walk runs it]"

FAKE = """#!/usr/bin/env python3
import sys
print("hello from NAME"); print("."); sys.stdout.flush()
for l in sys.stdin:
    print("echo: " + l.strip()); print("."); sys.stdout.flush()
"""


def write_fake(path, name):
    tmp = path + ".new"
    with open(tmp, "w") as f:
        f.write(FAKE.replace("NAME", name))
    os.chmod(tmp, os.stat(tmp).st_mode | stat.S_IXUSR)
    os.replace(tmp, path)


class Server:
    def __init__(self, binpath, logdir):
        env = dict(os.environ, PLAY_BIN=binpath, PLAY_LOG=logdir + "/", PLAY_SLOT="9", PLAY_TIMEOUT="10")
        self.p = subprocess.Popen([sys.executable, SERVER], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  text=True, env=env)
        self.n = 0
        self.plain = True

    def call(self, line):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": "tools/call",
                                       "params": {"name": "command", "arguments": {"line": line}}}) + "\n")
        self.p.stdin.flush()
        r = json.loads(self.p.stdout.readline())
        text = r["result"]["content"][0]["text"]
        if self.plain:
            text = "\n".join(l for l in text.split("\n") if not l.startswith("[session time "))
        return text

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=10)


class RebuildTest(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.bin = os.path.join(self.d.name, "play")
        write_fake(self.bin, "one")
        self.s = Server(self.bin, self.d.name)

    def tearDown(self):
        self.s.close()
        self.d.cleanup()

    def test_launch_and_echo(self):
        r = self.s.call("look")
        self.assertIn("hello from one", r)
        self.assertIn("echo: look", r)
        self.assertNotIn("rebuilt", r)
        self.assertEqual(self.s.call("again"), "echo: again")

    def logs(self):
        import glob
        return sorted(glob.glob(self.d.name + "/slot9-*-run*.log"))

    def test_rebuild_mid_walk_does_not_relaunch(self):
        self.s.call("start x")
        time.sleep(0.05)
        write_fake(self.bin, "two")
        self.assertEqual(self.s.call("look"), "echo: look")
        self.assertEqual(self.s.call("more"), "echo: more")
        text = "".join(open(f).read() for f in self.logs())
        self.assertNotIn("RELAUNCH", text)
        self.assertNotIn("PICKED_UP", text)

    def test_the_walk_runs_a_pinned_copy(self):
        self.s.call("look")
        pin = os.path.join(self.d.name, "slot9-play.bin")
        self.assertTrue(os.path.isfile(pin), "the pinned copy is beside the logs")
        self.assertTrue(os.access(pin, os.X_OK))
        self.assertNotEqual(os.path.realpath(pin), os.path.realpath(self.bin))
        write_fake(self.bin, "two")
        self.assertIn("hello from one", open(pin).read())

    def test_start_picks_up_a_newer_binary(self):
        self.s.call("start x")
        time.sleep(0.05)
        write_fake(self.bin, "two")
        r = self.s.call("start y")
        self.assertTrue(r.startswith(PICKED_UP_TEXT + "\n"), r)
        self.assertIn("hello from two", r)
        self.assertNotIn("hello from one", r)
        self.assertEqual(self.s.call("more"), "echo: more")
        self.assertIn("RELAUNCH", "".join(open(f).read() for f in self.logs()))

    def test_start_with_no_newer_binary_does_not_relaunch(self):
        self.s.call("start x")
        r = self.s.call("start y")
        self.assertEqual(r, "echo: start y")
        self.assertNotIn("RELAUNCH", "".join(open(f).read() for f in self.logs()))

    def test_refused_start_does_not_relaunch(self):
        os.makedirs(os.path.join(HERE, "slot-start"), exist_ok=True)
        pin = os.path.join(HERE, "slot-start", "9")
        try:
            with open(pin, "w") as f:
                f.write("underfall\n")
            self.s.call("start underfall x")
            time.sleep(0.05)
            write_fake(self.bin, "two")
            r = self.s.call("start other x")
            self.assertIn("error pinned", r)
            self.assertNotIn("hello from two", r)
            self.assertEqual(self.s.call("more"), "echo: more")
        finally:
            if os.path.exists(pin):
                os.remove(pin)

    def test_restart(self):
        self.s.call("look")
        r = self.s.call("restart")
        self.assertEqual(r, "hello from one")
        self.assertEqual(self.s.call("x"), "echo: x")

    def test_restart_picks_up_a_newer_binary(self):
        self.s.call("look")
        time.sleep(0.05)
        write_fake(self.bin, "two")
        r = self.s.call("restart")
        self.assertTrue(r.startswith(PICKED_UP_TEXT + "\n"), r)
        self.assertIn("hello from two", r)
        self.assertEqual(self.s.call("x"), "echo: x")

    def test_each_start_is_its_own_log(self):
        import glob
        self.s.call("help")
        self.s.call("start a champion")
        self.s.call("look")
        self.s.call("start b champion")
        self.s.call("look")
        logs = sorted(glob.glob(self.d.name + "/slot9-*-run*.log"))
        self.assertEqual(len(logs), 2)
        a, b = [open(p).read() for p in logs]
        self.assertIn("start a champion", a)
        self.assertIn("help", a)
        self.assertNotIn("start b", a)
        self.assertIn("start b champion", b)
        self.assertNotIn("start a", b)

    def test_restart_first(self):
        self.assertEqual(self.s.call("restart"), "hello from one")


class SelfReloadTest(unittest.TestCase):
    def test_script_change_reloads_without_initialize(self):
        import shutil
        d = tempfile.TemporaryDirectory()
        b = os.path.join(d.name, "play")
        write_fake(b, "one")
        script = os.path.join(d.name, "play-mcp.py")
        shutil.copy(SERVER, script)
        env = dict(os.environ, PLAY_BIN=b, PLAY_LOG=d.name + "/logs/", PLAY_SLOT="8", PLAY_TIMEOUT="10")
        p = subprocess.Popen([sys.executable, script], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                             text=True, env=env)

        def rpc(n, method, params):
            p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params}) + "\n")
            p.stdin.flush()
            return json.loads(p.stdout.readline())

        rpc(1, "initialize", {"protocolVersion": "2025-06-18"})
        r = rpc(2, "tools/call", {"name": "command", "arguments": {"line": "look"}})
        self.assertIn("hello from one", r["result"]["content"][0]["text"])
        time.sleep(0.05)
        src = open(script).read().replace('rep += "\\n" + time_line(', 'rep += "\\nMARKER-NEW\\n" + time_line(')
        self.assertIn("MARKER-NEW", src)
        with open(script, "w") as f:
            f.write(src)
        r = rpc(3, "tools/call", {"name": "command", "arguments": {"line": "look"}})
        text = r["result"]["content"][0]["text"]
        self.assertTrue(text.startswith("[rig: the play tool was updated -- a fresh game was started; send start again]\n"), text)
        self.assertIn("MARKER-NEW", text)
        self.assertIn("hello from one", text)
        r = rpc(4, "tools/call", {"name": "command", "arguments": {"line": "more"}})
        text = r["result"]["content"][0]["text"]
        self.assertIn("MARKER-NEW", text)
        self.assertNotIn("updated", text)
        p.stdin.close()
        p.wait(timeout=10)
        import glob
        logs = "".join(open(f).read() for f in glob.glob(d.name + "/logs/*.log"))
        self.assertIn("RELOAD", logs)
        d.cleanup()


LURE_FAKE = """#!/usr/bin/env python3
import sys
side = sys.argv[sys.argv.index("--lure-log") + 1]
print("hello"); print("."); sys.stdout.flush()
frame = 0
for l in sys.stdin:
    l = l.strip()
    if l.startswith("step"):
        frame += 1800
    if l.startswith("start"):
        frame = 100
    if l.startswith("fork"):
        frame = 400
    open(side, "a").write("f%d lure seen: B1\\n" % frame)
    print("t=%d champion hp10/10 free @0.0,0.0 y0.0" % frame)
    print("  lure seen: LEAK")
    print('woke: time t=%d ran=1f ev="lure reached: B2"' % frame)
    print("."); sys.stdout.flush()
"""


class LureTest(unittest.TestCase):
    def test_reply_never_says_lure_and_log_does(self):
        import glob
        d = tempfile.TemporaryDirectory()
        b = os.path.join(d.name, "play")
        with open(b, "w") as f:
            f.write(LURE_FAKE)
        os.chmod(b, 0o755)
        s = Server(b, d.name)
        s.plain = False
        r1 = s.call("start x champion")
        r2 = s.call("step 30s")
        forked = s.call("fork 1")
        after = s.call("step 30s")
        s.close()
        for r in (r1, r2):
            self.assertNotIn("lure", r)
        # a fork rewinds the game's clock, not the session's
        self.assertIn("[session time 0:30 ", forked)
        self.assertIn("[session time 1:00 ", after)
        self.assertTrue(r1.endswith("[session time 0:00 -- the session runs at least 10:00]"), r1)
        self.assertTrue(r2.endswith("[session time 0:30 -- the session runs at least 10:00]"), r2)
        log = open(glob.glob(d.name + "/slot9-*.log")[0]).read()
        self.assertIn("    lure seen: B1", log)
        self.assertIn("lure seen: B1", log)


class WalkStatusTest(unittest.TestCase):
    def run_status(self, last_t, extra=""):
        d = tempfile.mkdtemp()
        p = os.path.join(d, "slot1-x.log")
        open(p, "w").write(
            "2026-12-12T10:00:00.000Z CALL\n    start x champion\n"
            "2026-12-12T10:00:00.100Z REPLY\n    t=8955 blood mage hp10/10 free @0.0,0.0 y0.0\n"
            "2026-12-12T10:00:01.000Z CALL\n    step 1\n"
            "2026-12-12T10:00:01.100Z REPLY\n    t=%d blood mage hp10/10 free @0.0,0.0 y0.0\n%s" % (last_t, extra))
        return subprocess.run([sys.executable, os.path.join(HERE, "walk-status.py"), p],
                              capture_output=True, text=True)

    def test_not_met_gives_the_neutral_message(self):
        r = self.run_status(8955 + 3660)
        self.assertEqual(r.returncode, 1)
        self.assertIn("The session is not over: you have played 1:01 of at least 10:00. "
                      "Keep playing; try something you have not tried yet.", r.stdout)

    def test_met_by_time_or_death(self):
        self.assertEqual(self.run_status(8955 + 36000).returncode, 0)
        self.assertEqual(self.run_status(8955 + 600, "    woke: dead t=9555\n").returncode, 0)

    def test_a_fork_at_the_end_does_not_unplay_the_walk(self):
        r = self.run_status(8955 + 36000, "2026-12-12T10:00:02.000Z CALL\n    fork 1\n"
                            "2026-12-12T10:00:02.100Z REPLY\n    t=9000 blood mage hp10/10 free @0.0,0.0 y0.0\n")
        self.assertEqual(r.returncode, 0, r.stdout)

    def run_world(self, scn, extra):
        d = tempfile.mkdtemp()
        p = os.path.join(d, "slot1-x.log")
        open(p, "w").write(
            "2026-12-12T10:00:00.000Z CALL\n    start %s champion\n"
            "2026-12-12T10:00:00.100Z REPLY\n    t=100 champion hp10/10 free @0.0,0.0 y0.0\n"
            "2026-12-12T10:00:01.000Z CALL\n    step 60\n"
            "2026-12-12T10:00:01.100Z REPLY\n    t=700 champion hp0/10 free @0.0,0.0 y0.0\n%s" % (scn, extra))
        return subprocess.run([sys.executable, os.path.join(HERE, "walk-status.py"), p],
                              capture_output=True, text=True)

    def test_a_death_on_the_underfall_is_not_an_ending(self):
        dead = "    ev +1 dead you died\n    woke: dead t=700\n"
        for scn in ("underfall", "underfall_walk", "underfall_lake", "underfall_hill", "underfall_root", "shelf"):
            self.assertEqual(self.run_world(scn, dead).returncode, 1, scn)
        self.assertEqual(self.run_world("gnawers", dead).returncode, 0)


class PinTest(unittest.TestCase):
    def test_a_pinned_slot_plays_only_its_scenario(self):
        d = tempfile.TemporaryDirectory()
        b = os.path.join(d.name, "play")
        write_fake(b, "one")
        os.makedirs(os.path.join(HERE, "slot-start"), exist_ok=True)
        pin = os.path.join(HERE, "slot-start", "9")
        try:
            with open(pin, "w") as f:
                f.write("underfall\n")
            s = Server(b, d.name)
            r = s.call("start underfall_walk elementalist")
            self.assertIn("pinned", r)
            self.assertNotIn("echo: start", r)
            self.assertIn("scenario: underfall", s.call("list"))
            self.assertIn("echo: start underfall elementalist", s.call("start underfall elementalist"))
            self.assertIn("pinned", s.call("start underfall top novice"))
            with open(pin, "w") as f:
                f.write("underfall novice\n")
            for other in ("start underfall top novice", "start underfall champion",
                          "obs; start underfall top novice"):
                r = s.call(other)
                self.assertIn("error pinned: this slot plays only `start underfall novice`.", r)
                self.assertNotIn("echo", r)
            self.assertIn("echo: start underfall novice", s.call("start underfall novice"))
            os.remove(pin)  # a runner clears it, no restart
            self.assertIn("echo: start underfall_walk x", s.call("start underfall_walk x"))
            s.close()
        finally:
            if os.path.exists(pin):
                os.remove(pin)


class SaveTest(unittest.TestCase):
    def test_a_tester_save_writes_nothing(self):
        d = tempfile.TemporaryDirectory()
        b = os.path.join(d.name, "play")
        write_fake(b, "one")
        s = Server(b, d.name)
        s.call("start underfall x")
        r = s.call("save /some/where/tape.txt")
        self.assertIn("kept for you", r)
        self.assertNotIn("echo: save", r)
        s.close()


if __name__ == "__main__":
    unittest.main()
