#!/usr/bin/env python3
"""Tests for audit-transcript.py with synthetic transcripts (stdlib unittest)."""
import json, os, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
AUDIT = os.path.join(HERE, "audit-transcript.py")


def transcript(tools, prompt="start underfall champion"):
    rows = [{"type": "user", "rowSource": "recorded", "message": {"role": "user", "content": prompt}}]
    for i, t in enumerate(tools):
        rows.append({"type": "assistant", "message": {"role": "assistant", "content": [
            {"type": "tool_use", "id": "t%d" % i, "name": t, "input": {"line": "help"}}]}})
    return rows


def run(tools, slot=2, agent_type=None, offered=None, meta=True, prefix=True):
    d = tempfile.mkdtemp()
    base = os.path.join(d, "agent-x")
    with open(base + ".jsonl", "w") as f:
        for r in transcript(tools):
            f.write(json.dumps(r) + "\n")
    if meta:
        with open(base + ".meta.json", "w") as f:
            json.dump({"agentType": agent_type or "blind-playtester-%d" % slot, "model": "sonnet"}, f)
    if prefix:
        with open(base + ".prefix.json", "w") as f:
            json.dump({"state": {"toolNames": offered if offered is not None else ["mcp__play%d__command" % slot]}}, f)
    p = subprocess.run([sys.executable, AUDIT, base + ".jsonl"], capture_output=True, text=True)
    return p.returncode, p.stdout


class Audit(unittest.TestCase):
    def test_own_slot_passes(self):
        for n in (1, 2, 3):
            rc, out = run(["mcp__play%d__command" % n] * 3, slot=n)
            self.assertEqual(rc, 0, out)

    def test_other_slot_fails(self):
        rc, out = run(["mcp__play1__command"], slot=2)
        self.assertEqual(rc, 1, out)
        self.assertIn("only `mcp__play2__command` is allowed", out)

    def test_other_tool_fails(self):
        for t in ("Bash", "Read", "mcp__other__command"):
            rc, out = run(["mcp__play2__command", t], slot=2)
            self.assertEqual(rc, 1, out)

    def test_handback_warns(self):
        rc, out = run(["mcp__play2__command", "SubagentHandback"], slot=2,
                      offered=["mcp__play2__command", "SubagentHandback"])
        self.assertEqual(rc, 0, out)
        self.assertIn("WARN", out)

    def test_a_tester_who_forks_is_noted_not_failed(self):
        d = tempfile.mkdtemp()
        base = os.path.join(d, "agent-x")
        rows = transcript(["mcp__play2__command"])
        rows[1]["message"]["content"][0]["input"] = {"line": "fork 1 then step 1s"}
        with open(base + ".jsonl", "w") as f:
            for r in rows:
                f.write(json.dumps(r) + "\n")
        with open(base + ".meta.json", "w") as f:
            json.dump({"agentType": "blind-playtester-2", "model": "sonnet"}, f)
        with open(base + ".prefix.json", "w") as f:
            json.dump({"state": {"toolNames": ["mcp__play2__command"]}}, f)
        p = subprocess.run([sys.executable, AUDIT, base + ".jsonl"], capture_output=True, text=True)
        self.assertEqual(p.returncode, 0, p.stdout)
        self.assertIn("WARN", p.stdout)
        self.assertIn("forked the walk", p.stdout)

    def test_odd_agent_type_fails_but_names_the_slot(self):
        rc, out = run(["mcp__play3__command"], slot=3, agent_type="blind-playtester")
        self.assertEqual(rc, 1, out)
        self.assertNotIn("N unknown", out)

    def test_no_meta_slot_from_prefix(self):
        rc, out = run(["mcp__play2__command"], slot=2, meta=False)
        self.assertEqual(rc, 0, out)
        rc, out = run(["mcp__play1__command"], slot=2, meta=False)
        self.assertEqual(rc, 1, out)

    def test_no_slot_known_fails(self):
        rc, out = run(["mcp__play2__command"], meta=False, prefix=False)
        self.assertEqual(rc, 1, out)


if __name__ == "__main__":
    unittest.main()
