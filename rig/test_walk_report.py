#!/usr/bin/env python3
"""Tests for walk-report.py on a synthetic play log (stdlib unittest)."""
import os, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
LOG = """2026-12-12T10:00:00.000Z SERVER START
    bin=x
2026-12-12T10:00:01.000Z CALL
    start underfall champion
2026-12-12T10:00:01.100Z REPLY
    t=0 champion hp1000/1000 free ground @0.0,0.0 y5.0 look 0/0
2026-12-12T10:00:02.000Z CALL
    do goto 100 0
2026-12-12T10:00:02.100Z REPLY
    t=3600 champion hp1000/1000 free ground @100.0,0.0 y5.0 look 0/0
    ev f3000 cue A1 nest
    woke: arrived t=3600 ran=3600f hp=1000/1000
2026-12-12T10:00:03.000Z CALL
    step 30s
2026-12-12T10:00:03.100Z REPLY
    t=5400 champion hp1000/1000 free ground @100.5,0.0 y5.0 look 0/0
    woke: stuck t=5400 why="no nearer"
2026-12-12T10:00:04.000Z CALL
    do auto 5s
2026-12-12T10:00:04.100Z REPLY
    t=5700 champion hp0/1000 free ground @100.5,0.0 y5.0 look 0/0
    woke: dead t=5700
"""
REPORT = """REPORT
3b. Where I was when I stopped
   frame 5700: dead
4. I wish I could ...
   climb the column
5. x
"""


HOPS = """2026-12-12T10:00:00.000Z HANDS
    on
2026-12-12T10:00:00.000Z SERVER START
    bin=x
2026-12-12T10:00:01.000Z CALL
    hop run 2m
2026-12-12T10:00:01.100Z REPLY
    hop 1: missed -- from @10.0,20.0 y5.0 to @13.0,20.0 y1.0
      rose 3.9 m; came down 4.0 m lower than take-off, 3.0 m from it
2026-12-12T10:00:02.000Z CALL
    hop
2026-12-12T10:00:02.100Z REPLY
    hop 2: hands -- from @10.5,20.0 y5.0 to @13.0,20.0 y6.0
2026-12-12T10:00:03.000Z CALL
    hop at 13 20
2026-12-12T10:00:03.100Z REPLY
    hop 3: made -- from @10.0,20.0 y5.0 to @13.0,20.0 y5.0
2026-12-12T10:00:04.000Z CALL
    hops
2026-12-12T10:00:04.100Z REPLY
    hops: 3
"""


class WalkReport(unittest.TestCase):
    def test_hops(self):
        d = tempfile.mkdtemp()
        lp = os.path.join(d, "slot1-h.log")
        with open(lp, "w") as f:
            f.write(HOPS)
        out = subprocess.run([sys.executable, os.path.join(HERE, "walk-report.py"), lp],
                             capture_output=True, text=True).stdout
        self.assertIn("**Hands mode**", out)
        self.assertIn("**Hops**: 3 (made 1, landed 0, missed 1, by the hands 1, in the water 0)", out)
        self.assertIn("missed: from @10,20 y5 to @13,20 y1", out)
        self.assertIn("missed again from the same place: 2 from @10,20 y5", out)

    def test_report(self):
        d = tempfile.mkdtemp()
        lp, rp = os.path.join(d, "slot1-x.log"), os.path.join(d, "r.txt")
        open(lp, "w").write(LOG)
        open(rp, "w").write(REPORT)
        out = subprocess.run([sys.executable, os.path.join(HERE, "walk-report.py"), lp, "--report", rp],
                             capture_output=True, text=True).stdout
        self.assertIn("5700 frames = 95 s", out)
        self.assertIn("f3600 `do goto 100 0`", out)
        self.assertIn("f3600 `ev f3000 cue A1 nest`", out)
        self.assertIn("woke: stuck", out)
        self.assertIn("f3600-f5700", out)  # the stall
        self.assertIn("f5700 died", out)
        self.assertIn("climb the column", out)

    def test_bot_kickouts_are_listed_with_the_stuck_ones(self):
        log = LOG.replace('woke: stuck t=5400 why="no nearer"',
                          'woke: cannot t=5400 why="a face 8 m high lies across the way"')
        out = self.run_report(log)
        self.assertIn("woke: cannot", out)
        self.assertIn("a face 8 m high", out)

    def test_stop_lines_are_kept_whole(self):
        why = "the stone you came from is 31.5 m back, 12.0 m down; " + "x" * 200 + " @412.5,-88.0"
        log = LOG.replace('woke: stuck t=5400 why="no nearer"', 'woke: slow t=5400 why="%s"' % why)
        out = self.run_report(log)
        self.assertIn(why, out)

    def test_a_fork_is_not_time_passed(self):
        # 600 frames, a fork back to frame 300, then 60 more: 660 played, not 360.
        def reply(cmd, t, woke):
            return ("2026-01-01T00:00:0%dZ CALL\n    %s\n2026-01-01T00:00:0%dZ REPLY\n"
                    "    t=%d champion hp1000/1000 free ground @0.0,0.0 y0.0 look 0/0\n"
                    "    woke: %s t=%d ran=0f hp=1000/1000 run=r1.1 pic=1\n") % (
                        1, cmd, 2, t, woke, t)
        log = ("2026-01-01T00:00:00Z SIGHT\n    text\n"
               + reply("start underfall champion", 0, "time")
               + reply("step 10s", 600, "time")
               + reply("fork 1", 300, "time")
               + reply("step 1s", 360, "time"))
        out = self.run_report(log)
        self.assertIn("660 frames", out)
        self.assertIn("**Forks** (review strip", out)
        self.assertIn("`fork 1`", out)

    def run_report(self, log, *extra):
        d = tempfile.mkdtemp()
        lp = os.path.join(d, "slot1-x.log")
        open(lp, "w").write(log)
        return subprocess.run([sys.executable, os.path.join(HERE, "walk-report.py"), lp, *extra],
                              capture_output=True, text=True).stdout

    def test_late_start_counts_from_its_own_frame(self):
        log = LOG.replace("t=0 ", "t=8955 ").replace("t=3600", "t=12555").replace(
            "t=5400", "t=14355").replace("t=5700", "t=14655")
        out = self.run_report(log)
        self.assertIn("5700 frames = 95 s", out)
        self.assertNotIn("14655 frames", out)

    def test_indented_lure_lines_match_with_anchor(self):
        log = LOG.replace("    ev f3000 cue A1 nest", "    lure reached: A1 nest")
        out = self.run_report(log, "--marker", "^lure (reached|seen): ")
        self.assertIn("`lure reached: A1 nest`", out)

    def test_class_names_with_a_space(self):
        log = LOG.replace("champion hp", "blood mage hp")
        out = self.run_report(log, "--marker", r"cue[: ]")
        self.assertIn("5700 frames = 95 s", out)
        self.assertIn("Positions", out)
        self.assertIn("@100", out)
        out = self.run_report(LOG.replace("champion hp", "dual mage hp"))
        self.assertIn("Farthest from the start**: 100 m", out)

    def test_what_was_passed(self):
        d = tempfile.mkdtemp()
        lp = os.path.join(d, "slot1-y.log")
        open(lp, "w").write(LOG.replace(
            "    ev f3000 cue A1 nest\n",
            "    passed walk=60s lines=6 empty=25s at=@40,0 ahead=100/120\n"))
        out = subprocess.run([sys.executable, os.path.join(HERE, "walk-report.py"), lp],
                             capture_output=True, text=True, check=True).stdout
        self.assertIn("1 long walks (60 s), 6 lines; longest stretch with nothing: 25 s at @40,0", out)

    def test_early_presses_are_counted_and_only_when_there_are_some(self):
        d = tempfile.mkdtemp()
        outs = []
        for name, text in (("a", LOG), ("b", LOG.replace(
                "    woke: dead t=5700\n",
                "    woke: dead t=5700\n"
                "    REACTION early press frame=5690 key=dodge after=4 of=mark limit=15\n"
                "    REACTION chained answer frame=5695 key=lmb after=15 of=sagging\n"))):
            lp = os.path.join(d, "slot1-%s.log" % name)
            with open(lp, "w") as f:
                f.write(text)
            outs.append(subprocess.run([sys.executable, os.path.join(HERE, "walk-report.py"), lp],
                                       capture_output=True, text=True, check=True).stdout)
        self.assertNotIn("Early presses", outs[0])
        self.assertNotIn("Chained answers", outs[0])
        self.assertIn("**Chained answers**: 1, pressed before the reply that showed it was read: "
                      "f5695 lmb 15 after sagging", outs[1])
        self.assertIn("**Early presses**: 1, sooner than 15 frames after something showed: "
                      "f5690 dodge 4 after mark", outs[1])


if __name__ == "__main__":
    unittest.main()


class TesterModelTest(unittest.TestCase):
    def test_model_from_flag_meta_and_transcript(self):
        import importlib.util, json, os, tempfile
        spec = importlib.util.spec_from_file_location("wr", os.path.join(os.path.dirname(__file__), "walk-report.py"))
        wr = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(wr)
        self.assertEqual(wr.tester_model("claude-haiku-5-5", None), "claude-haiku-5-5")
        with tempfile.TemporaryDirectory() as d:
            tr = os.path.join(d, "agent-x.jsonl")
            with open(tr, "w") as f:
                f.write(json.dumps({"type": "assistant", "message": {"model": "claude-haiku-5-5"}}) + "\n")
            self.assertEqual(wr.tester_model(None, tr), "claude-haiku-5-5")
            with open(os.path.join(d, "agent-x.meta.json"), "w") as f:
                json.dump({"model": "claude-sonnet-5-5"}, f)
            self.assertEqual(wr.tester_model(None, tr), "claude-sonnet-5-5")
        self.assertTrue(wr.tester_model(None, None).startswith("unknown"))
