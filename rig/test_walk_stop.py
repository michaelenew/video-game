#!/usr/bin/env python3
"""Tests for walk-stop.py and walks.py on made-up logs and hook JSON (stdlib unittest).
Everything is in a temporary directory (BLIND_LOGS, --root), never /tmp/blind-logs."""
import json, os, subprocess, sys, tempfile, time, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
MESSAGE = ("The session is not over: you have played 1:00 of at least 10:00. "
           "Keep playing; try something you have not tried yet.")


def log_text(frames):
    return ("2026-12-12T10:00:00.000Z CALL\n    start underfall champion\n"
            "2026-12-12T10:00:01.000Z REPLY\n    t=0 champion hp9/9 free ground @0,0 y0 look 0/0\n"
            "2026-12-12T10:00:02.000Z CALL\n    step\n"
            "2026-12-12T10:00:03.000Z REPLY\n    t=%d champion hp9/9 free ground @1,0 y0 look 0/0\n" % frames)


class Rig(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.d = tmp.name
        self.env = dict(os.environ, BLIND_LOGS=self.d, PYTHONDONTWRITEBYTECODE="1")
        self.transcript = self.make_transcript("a1")
        self.stamp = 0

    def make_transcript(self, agent):
        path = os.path.join(self.d, "agent-%s.jsonl" % agent)
        now = time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime())
        lines = [{"type": "user", "rowSource": "recorded", "timestamp": now,
                  "message": {"content": "start underfall champion"}},
                 {"type": "assistant", "timestamp": now, "message": {"content": [
                     {"type": "tool_use", "name": "mcp__play1__command", "input": {"line": "help"}},
                     {"type": "text", "text": "REPORT: I walked."}]}}]
        with open(path, "w") as f:
            f.write("".join(json.dumps(l) + "\n" for l in lines))
        with open(path[:-6] + ".meta.json", "w") as f:
            json.dump({"agentType": "blind-playtester-1", "model": "x"}, f)
        return path

    def log(self, frames, text=None):
        self.stamp += 1
        name = "slot1-%s-run%d.log" % (time.strftime("%Y%m%dT%H%M%S", time.gmtime()), self.stamp)
        with open(os.path.join(self.d, name), "w") as f:
            f.write(log_text(frames) if text is None else text)
        return os.path.join(self.d, name)

    def hook(self, agent="a1", kind="blind-playtester-1", event="SubagentStop", **extra):
        data = dict({"hook_event_name": event, "agent_type": kind, "agent_id": agent,
                     "agent_transcript_path": self.make_transcript(agent)}, **extra)
        r = subprocess.run([sys.executable, os.path.join(HERE, "walk-stop.py"), "1"], env=self.env,
                           input=json.dumps(data), capture_output=True, text=True)
        self.assertEqual((r.returncode, r.stderr), (0, ""))
        return json.loads(r.stdout) if r.stdout else None

    def reports(self):
        out = []
        for n in sorted(os.listdir(self.d)):
            if n.endswith("-report.md"):
                with open(os.path.join(self.d, n)) as f:
                    out.append(f.read())
        return out

    def test_short_blocks_with_exactly_the_message(self):
        self.log(3600)
        self.assertEqual(self.hook(), {"decision": "block", "reason": MESSAGE})
        self.assertEqual(self.reports(), [])

    def test_hand_back_is_denied_with_the_same_message(self):
        self.log(3600)
        out = self.hook(event="PreToolUse", tool_name="SubagentHandback", tool_input={"message": "bye"})
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny")
        self.assertEqual(out["hookSpecificOutput"]["permissionDecisionReason"], MESSAGE)

    def test_sixth_time_lets_go_not_met(self):
        self.log(3600)
        for _ in range(5):
            self.assertIsNotNone(self.hook())
        self.assertIsNone(self.hook())
        report, = self.reports()
        self.assertIn("**Resumes**: 5", report)
        self.assertIn("NOT MET", report)

    def test_met_writes_report_audit_and_words(self):
        self.log(36000)
        self.assertIsNone(self.hook(event="PreToolUse", tool_name="SubagentHandback",
                                    tool_input={"message": "REPORT handed back"}))
        self.assertIsNone(self.hook())  # the stop after the hand-back keeps the handed words
        report, = self.reports()
        self.assertIn("**Audit**: PASS", report)
        self.assertIn("**Minimum**: MET", report)
        self.assertIn("600 s of game time", report)
        words, = [n for n in os.listdir(self.d) if n.endswith("-tester.txt")]
        with open(os.path.join(self.d, words)) as f:
            self.assertEqual(f.read(), "REPORT handed back\n")

    def test_broken_log_lets_go_and_says_so(self):
        self.log(0, text="\x00garbage\n")
        self.assertIsNone(self.hook())
        report, = self.reports()
        self.assertIn("**Rig error**", report)
        self.assertIn("not a play log", report)

    def test_no_log_and_bad_state_let_go(self):
        self.assertIsNone(self.hook())
        self.assertIn("no run log", self.reports()[0])
        self.log(3600)
        with open(os.path.join(self.d, "slot1-state.json"), "w") as f:
            f.write("{")
        self.assertIsNone(self.hook(agent="a2"))

    def test_second_run_counts_again(self):
        self.log(3600)
        for _ in range(5):
            self.hook()
        self.assertIsNone(self.hook())
        self.log(3600)
        self.assertIsNotNone(self.hook(agent="b2"))

    def test_one_agent_cannot_be_held_past_the_total(self):
        blocks = 0
        for _ in range(4):
            self.log(3600)
            blocks += sum(1 for _ in range(6) if self.hook())
        self.assertEqual(blocks, 10)

    def test_other_agents_are_ignored(self):
        self.log(3600)
        for kind in ("Explore", "blind-playtester-2", None):
            self.assertIsNone(self.hook(kind=kind))
        self.assertIsNone(self.hook(event="PreToolUse", tool_name="mcp__play1__command"))
        self.assertEqual(self.reports(), [])

    def walks(self, *args):
        return subprocess.run([sys.executable, os.path.join(HERE, "walks.py")] + list(args)
                              + ["--root", self.d], env=self.env, capture_output=True, text=True)

    def test_ready_status_finish_collect(self):
        os.makedirs(os.path.join(self.d, "target", "release"))
        self.env.pop("PLAY_BIN", None)
        self.assertIn("not built", self.walks("ready", "underfall").stdout)
        open(os.path.join(self.d, "target", "release", "play"), "w").close()
        out = self.walks("ready", "underfall").stdout
        self.assertIn('subagent_type="blind-playtester-3" prompt="start underfall champion"', out)
        self.assertIn("slot 1 is reserved", self.walks("ready", "underfall").stdout)
        time.sleep(1.1)
        self.log(3600)
        self.assertIn("slot 1: playing 1:00", self.walks("status").stdout)
        out = self.walks("finish", "1", self.transcript).stdout
        self.assertIn("NOT MET, audit PASS", out)
        self.assertIn(MESSAGE, out)
        self.assertIn("slot 1: finished NOT MET, audit PASS", self.walks("status").stdout)
        dest = os.path.join(self.d, "round")
        self.walks("collect", dest)
        self.assertEqual(sorted(n.rsplit("-", 1)[1] for n in os.listdir(dest)), ["report.md", "tester.txt"])
        self.assertFalse(os.path.exists(os.path.join(self.d, "rig", "slot-start", "1")))


if __name__ == "__main__":
    unittest.main()
