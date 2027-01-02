"""walk-tape.py: the command list and flags from a tiny synthetic run log (no game)."""
import contextlib
import importlib.util
import io
import os
import stat
import sys
import tempfile
import unittest

_spec = importlib.util.spec_from_file_location(
    "walk_tape", os.path.join(os.path.dirname(__file__), "walk-tape.py"))
wt = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(wt)

T = "2027-01-02T01:00:00.000Z "
HEAD = T + "SIGHT\n    both\n"
STATE = "    t=%d recruit hp%d/1000 free ground @1.0,%d.5 y0.0 look 0/0\n"


def call(line, reply="    ok\n"):
    return T + "CALL\n    " + line + "\n" + T + "REPLY\n" + reply


WALK = (HEAD + T + "HANDS\n    on\n" + T + "GREETING\n    play: `help` teaches it\n"
        + call("help") + call("start harrowgate recruit", STATE % (0, 1000, 0))
        + call("start arena champion", "    error pinned: this slot plays only `start harrowgate`.\n")
        + call("raw w 30; look 10", STATE % (30, 1000, 4) + STATE % (31, 9, 9))
        + T + "SIDE\n" + STATE.replace("    t", "    f31 t") % (31, 9, 9)
        + call("save mine.txt", "    saved: your play is kept for you; nothing more to do. Carry on playing.\n")
        + call("fight b65 15s", STATE % (900, 650, 9) + "    lure reached: x\n"))

# Stands in for `play`: answers each line with the state the walk had, writes the tape.
FAKE = """#!%s
import sys
hp = %d
at = {"start": (0, 1000, 0), "raw": (30, 1000, 4), "fight": (900, hp, 9)}
print("greeting\\n.")
for line in sys.stdin:
    w = line.split()
    if w[0] == "save":
        open(w[1], "w").write(" ".join(sys.argv[1:5]))
    if w[0] in at:
        print("t=%%d recruit hp%%d/1000 free ground @1.0,%%d.5 y0.0" %% at[w[0]])
    print("ok\\n.")
"""


class WalkTapeTest(unittest.TestCase):
    def run_main(self, log, hp=650):
        """main() on `log` against the stand-in: (exit code, what it said, the tape)."""
        with tempfile.TemporaryDirectory() as d:
            path, fake, out = (os.path.join(d, n) for n in ("slot1-x.log", "play", "t.tape"))
            with open(path, "w") as f:
                f.write(log)
            with open(fake, "w") as f:
                f.write(FAKE % (sys.executable, hp))
            os.chmod(fake, stat.S_IRWXU)
            said = io.StringIO()
            with contextlib.redirect_stdout(said), contextlib.redirect_stderr(said):
                code = wt.main([path, "--bin", fake, "--out", out])
            tape = None
            if os.path.exists(out):
                with open(out) as f:
                    tape = f.read()
        return code, said.getvalue(), tape

    def test_the_commands_are_the_testers_in_order_less_what_the_rig_answered(self):
        flags, todo = wt.plan(WALK)
        self.assertEqual([c for c, _ in todo],
                         ["help", "start harrowgate recruit", "raw w 30; look 10", "fight b65 15s"])
        self.assertEqual(flags, ["--sight", "both", "--hands"])

    def test_sight_and_hands_follow_the_log_unless_told(self):
        plain = WALK.replace(T + "HANDS\n    on\n", "").replace("    both\n", "    screen\n")
        self.assertEqual(wt.plan(plain)[0], ["--sight", "screen"])
        self.assertEqual(wt.plan(plain, "text", True)[0], ["--sight", "text", "--hands"])
        self.assertEqual(wt.plan(plain.replace(T + "SIGHT\n    screen\n", ""))[0], [])

    def test_a_relaunch_begins_the_walk_again(self):
        log = (HEAD + call("step 5") + T + "RELAUNCH\n    start: stopping the old game\n"
               + call("start harrowgate recruit") + call("step 9; save /x; obs") + call("quit") + call("obs"))
        self.assertEqual([c for c, _ in wt.plan(log)[1]],
                         ["start harrowgate recruit", "step 9; obs"])

    def test_no_start_is_refused_in_plain_words(self):
        code, said, tape = self.run_main(HEAD + call("help") + call("step 5"))
        self.assertEqual((code, tape), (2, None))
        self.assertIn("no `start <scenario>`", said)
        self.assertNotIn("Traceback", said)

    def test_a_replay_that_matches_says_so_and_warns_of_the_commit(self):
        code, said, tape = self.run_main(WALK)
        self.assertEqual(code, 0, said)
        self.assertEqual(tape, "--sight both --hands --shots")
        self.assertIn("agree at all 3 commands", said)
        self.assertIn("must both be built from the commit", said)

    def test_a_replay_that_parts_says_where(self):
        code, said, _ = self.run_main(WALK, hp=400)
        self.assertEqual(code, 1)
        self.assertIn("DIVERGED at command 4 of 4, `fight b65 15s`", said)


if __name__ == "__main__":
    unittest.main()
