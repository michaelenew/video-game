import json, os, stat, subprocess, sys, tempfile, time, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SERVER = os.path.join(HERE, "play-mcp.py")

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

    def call(self, line):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": "tools/call",
                                       "params": {"name": "command", "arguments": {"line": line}}}) + "\n")
        self.p.stdin.flush()
        r = json.loads(self.p.stdout.readline())
        return r["result"]["content"][0]["text"]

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

    def test_rebuild_relaunches(self):
        self.s.call("look")
        time.sleep(0.05)
        write_fake(self.bin, "two")
        r = self.s.call("start x")
        self.assertTrue(r.startswith("[rig: the game was rebuilt -- a fresh game was started; send start again]\n"), r)
        self.assertIn("hello from two", r)
        self.assertNotIn("hello from one", r)
        self.assertEqual(self.s.call("more"), "echo: more")
        log = [f for f in os.listdir(self.d.name) if f.endswith(".log")]
        self.assertEqual(len(log), 1)
        self.assertIn("RELAUNCH", open(os.path.join(self.d.name, log[0])).read())

    def test_restart(self):
        self.s.call("look")
        r = self.s.call("restart")
        self.assertEqual(r, "hello from one")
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


if __name__ == "__main__":
    unittest.main()
