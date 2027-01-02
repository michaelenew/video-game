#!/usr/bin/env python3
"""Tests for walks.py on made-up logs and project directories (stdlib unittest). Everything
is in a temporary directory (BLIND_LOGS, BLIND_PROJECTS, --root), never the real ones."""
import json, os, subprocess, sys, tempfile, time, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
MESSAGE = ("The session is not over: you have played 1:00 of at least 10:00. "
           "Keep playing; try something you have not tried yet.")
STARTUP = "2026-12-12T10:00:00.000Z SIGHT\n    both\n2026-12-12T10:00:00.000Z SERVER START\n    bin=x\n"


def log_text(frames, at=None):
    return ((at or stamp()) + " CALL\n    start underfall champion\n"
            "2026-12-12T10:00:01.000Z REPLY\n    t=0 champion hp9/9 free ground @0,0 y0 look 0/0\n"
            "2026-12-12T10:00:02.000Z CALL\n    step\n"
            "2026-12-12T10:00:03.000Z REPLY\n    t=%d champion hp9/9 free ground @1,0 y0 look 0/0\n" % frames)


def stamp(ago=0):
    return time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(time.time() - ago))


def use(name, id_, **inp):
    return {"type": "assistant", "message": {"stop_reason": "tool_use", "content": [
        {"type": "tool_use", "name": name, "id": id_, "input": inp}]}}


def result(id_):
    return {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": id_, "content": "ok"}]}}


def start():
    return [{"type": "user", "rowSource": "recorded", "message": {"content": "start underfall champion"}},
            use("mcp__play1__command", "t1", line="help"), result("t1")]


def handback(id_, words):
    return [use("SubagentHandback", id_, message=words), result(id_),
            {"type": "data-flow-records"}]


class Walks(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.d = tmp.name
        self.sub = os.path.join(self.d, "projects", "p", "s", "subagents")
        os.makedirs(self.sub)
        os.makedirs(os.path.join(self.d, "target", "release"))
        open(os.path.join(self.d, "target", "release", "play"), "w").close()
        self.env = dict(os.environ, BLIND_LOGS=self.d, BLIND_PROJECTS=os.path.join(self.d, "projects"),
                        PYTHONDONTWRITEBYTECODE="1")
        self.env.pop("PLAY_BIN", None)
        self.runs = 0

    def walks(self, *args):
        r = subprocess.run([sys.executable, os.path.join(HERE, "walks.py")] + list(args)
                           + ["--root", self.d], env=self.env, capture_output=True, text=True)
        self.assertEqual(r.stderr, "")
        return r.stdout

    def log(self, text, ago=0):
        self.runs += 1
        name = "slot1-%s-run%d.log" % (time.strftime("%Y%m%dT%H%M%S", time.gmtime(time.time() - ago)), self.runs)
        with open(os.path.join(self.d, name), "w") as f:
            f.write(text)

    def transcript(self, records, agent="a1", kind="blind-playtester-1"):
        path = os.path.join(self.sub, "agent-%s.jsonl" % agent)
        with open(path, "w") as f:
            f.write("".join(json.dumps(dict(r, timestamp=r.get("timestamp") or stamp())) + "\n" for r in records))
        with open(path[:-6] + ".meta.json", "w") as f:
            json.dump({"agentType": kind}, f)
        return path

    def report(self):
        name, = [n for n in os.listdir(self.d) if n.endswith("-report.md")]
        with open(os.path.join(self.d, name)) as f:
            return f.read()

    def pinned(self):
        return os.path.exists(os.path.join(self.d, "rig", "slot-start", "1"))

    def test_ready_hands_marks_each_slot_and_plain_ready_unmarks(self):
        self.walks("ready", "underfall", "--hands", "--stale-ok")
        marked = [os.path.join(self.d, "rig", "slot-start", "%d.hands" % n) for n in (1, 2, 3)]
        self.assertTrue(all(os.path.isfile(p) for p in marked))
        self.walks("ready", "underfall", "--force", "--stale-ok")
        self.assertFalse(any(os.path.isfile(p) for p in marked))

    def test_startup_logs_do_not_make_a_slot_busy(self):
        for n in (1, 2, 3):
            with open(os.path.join(self.d, "slot%d-20261212T100000-run1.log" % n), "w") as f:
                f.write(STARTUP)
        out = self.walks("ready", "underfall")
        self.assertIn('subagent_type="blind-playtester-3" prompt="start underfall champion"', out)
        self.assertIn("slot 1: ready, no tester yet", self.walks("status"))

    def test_a_walk_in_progress_is_busy(self):
        self.log(log_text(60))
        self.assertIn("slot 1 is playing", self.walks("ready", "underfall"))

    def test_playing_then_returned_is_audited_and_reported(self):
        self.walks("ready", "underfall")
        self.log(log_text(36000))
        self.transcript(start())
        self.transcript(start(), agent="zz", kind="Explore")
        self.assertIn("slot 1: playing 10:00", self.walks("status"))
        self.transcript(start() + handback("h1", "REPORT handed"))
        out = self.walks("status")
        self.assertIn("slot 1: finished MET, audit PASS", out)
        self.assertNotIn("resume", out)
        self.assertIn("600 s of game time", self.report())
        dest = os.path.join(self.d, "round")
        self.walks("collect", dest)
        self.assertEqual(sorted(n.rsplit("-", 1)[1] for n in os.listdir(dest)), ["build.txt", "report.md", "tester.txt"])
        self.assertFalse(self.pinned())

    def test_ended_in_plain_text_counts_as_returned(self):
        self.walks("ready", "underfall")
        self.log(log_text(36000))
        self.transcript(start() + [{"type": "assistant", "message": {
            "stop_reason": "end_turn", "content": [{"type": "text", "text": "done"}]}}])
        self.assertIn("finished MET", self.walks("status"))

    def test_a_slots_second_walk_is_not_given_the_log_of_its_first(self):
        first = os.path.join(self.d, "slot1-20261212T100000-run1.log")
        with open(first, "w") as f:
            f.write(log_text(60000, "2026-12-12T10:00:00.000Z"))
        self.walks("ready", "underfall", "--force")
        with open(first, "a") as f:  # the new tester's `help`, before its own `start`
            f.write(stamp() + " CALL\n    help\n" + stamp() + " REPLY\n    BOT\n")
        self.log(log_text(36100))
        self.transcript(start() + handback("h", "REPORT"))
        out = self.walks("status")
        self.assertIn("finished MET", out)
        self.assertNotIn("20261212T100000", out)

    def test_collect_releases_the_slots_a_small_round_did_not_use(self):
        self.walks("ready", "underfall")
        self.log(log_text(36000))
        self.transcript(start() + handback("h", "REPORT"))
        out = self.walks("collect", os.path.join(self.d, "round"))
        self.assertIn("slot 2: no tester was sent; released", out)
        self.assertIn("Send these three", self.walks("ready", "underfall"))

    def test_a_note_copied_in_with_an_older_time_does_not_hide_a_tester(self):
        self.walks("ready", "underfall")
        self.log(log_text(36000))
        note = {"type": "attachment", "timestamp": "2026-01-01T00:00:00Z", "attachment": {
            "type": "queued_command", "prompt": "At this point Claude was answered or interrupted "
            "in a way not shown here; that may have refused or stopped something Claude proposed."}}
        self.transcript([note] + start() + handback("h", "REPORT"))
        self.assertIn("finished MET, audit PASS", self.walks("status"))

    def test_a_tester_who_starts_again_at_the_end_is_judged_by_its_long_run(self):
        self.walks("ready", "underfall")
        self.log(log_text(36100))
        self.log(log_text(60))
        self.transcript(start() + handback("h", "REPORT"))
        out = self.walks("status")
        self.assertIn("finished MET", out)
        self.assertIn("run1-report.md", out)

    def test_a_walk_in_the_servers_own_first_log_and_started_again_is_its_long_run(self):
        # The first run goes into the log named for when the server came up, hours before.
        self.walks("ready", "underfall")
        with open(os.path.join(self.d, "slot1-20261212T100000-run1.log"), "w") as f:
            f.write(STARTUP + log_text(36100))
        self.log(log_text(60))
        self.transcript(start() + handback("h", "REPORT"))
        self.assertIn("slot1-20261212T100000-run1-report.md", self.walks("status"))

    def test_help_written_to_the_last_walks_log_does_not_make_it_this_walk(self):
        self.log(log_text(40000, stamp(600)), ago=600)
        self.walks("ready", "underfall", "--force")
        self.log(log_text(36100))
        self.transcript(start() + handback("h", "REPORT"))
        self.assertIn("run2-report.md", self.walks("status"))

    def test_a_leads_own_words_copied_in_void_the_walk(self):
        self.walks("ready", "underfall")
        self.log(log_text(36000))
        note = {"type": "attachment", "attachment": {
            "type": "queued_command", "prompt": "see whether they find the way up"}}
        self.transcript([note] + start() + handback("h", "REPORT"))
        self.assertIn("audit FAIL", self.walks("status"))

    def test_a_tester_from_before_ready_is_not_this_rounds(self):
        self.transcript([dict(r, timestamp="2026-01-01T00:00:00Z") for r in start() + handback("h", "old")])
        self.walks("ready", "underfall")
        self.assertIn("slot 1: ready, no tester yet", self.walks("status"))

    def test_short_walk_is_resumed_and_handled_again(self):
        self.walks("ready", "underfall")
        self.log(log_text(3600))
        first = start() + handback("h1", "too soon")
        self.transcript(first)
        out = self.walks("status")
        self.assertIn("finished NOT MET", out)
        self.assertIn("resume agent a1", out)
        self.assertIn("  " + MESSAGE + "\n", out)
        self.walks("collect", os.path.join(self.d, "round"))
        self.assertTrue(self.pinned())
        resumed = first + [{"type": "user", "message": {"content": MESSAGE}},
                           use("mcp__play1__command", "t2", line="step"), result("t2")]
        self.transcript(resumed)
        self.assertIn("slot 1: playing", self.walks("status"))
        self.log(log_text(36000))
        self.transcript(resumed + handback("h2", "REPORT the second"))
        self.assertIn("finished MET", self.walks("status"))
        reports = [n for n in os.listdir(self.d) if n.endswith("run2-report.md")]
        with open(os.path.join(self.d, reports[0])) as f:
            self.assertIn("**Resumes**: 1", f.read())
        with open(os.path.join(self.d, reports[0].replace("-report.md", "-tester.txt"))) as f:
            self.assertEqual(f.read(), "REPORT the second\n")

    def test_finish_by_hand(self):
        self.log(log_text(3600))
        out = self.walks("finish", "1", self.transcript(start() + handback("h", "x")))
        self.assertIn("NOT MET, audit PASS", out)
        self.assertIn(MESSAGE, out)


if __name__ == "__main__":
    unittest.main()
