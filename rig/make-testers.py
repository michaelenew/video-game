#!/usr/bin/env python3
"""make-testers.py: write .claude/agents/blind-playtester-{1,2,3}.md from ONE body.

The body is rig/blind-playtester.body.md; each agent differs only in its name and
its tool `mcp__playN__command` and its slot in the hooks (rig/walk-stop.py, which holds a
tester to the session minimum; scoped to these agents, never in .claude/settings.json). Never edit the agent files by hand.
  make-testers.py          write them
  make-testers.py --check  exit 1 if any is missing or differs from what would be written
"""
import os, sys

SLOTS = 3
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HEAD = """---
name: blind-playtester-{n}
description: A first-time player who can only send commands to the game and read its replies, on game slot {n}. Use for blind playtests; the prompt must be only `start <scenario> <class>` (see rig/README.md). Never two testers on the same slot at once. Never give it source, design text or hints.
model: sonnet
tools: mcp__play{n}__command
omitClaudeMd: true
hooks:
  Stop:
    - hooks:
        - type: command
          command: 'python3 "${{CLAUDE_PROJECT_DIR:-.}}/rig/walk-stop.py" {n} || true'
          timeout: 120
  PreToolUse:
    - matcher: "SubagentHandback"
      hooks:
        - type: command
          command: 'python3 "${{CLAUDE_PROJECT_DIR:-.}}/rig/walk-stop.py" {n} || true'
          timeout: 120
---

"""


def want():
    body = open(os.path.join(ROOT, "rig", "blind-playtester.body.md"), encoding="utf-8").read()
    return {os.path.join(ROOT, ".claude", "agents", "blind-playtester-%d.md" % n): HEAD.format(n=n) + body
            for n in range(1, SLOTS + 1)}


def main(argv):
    bad = 0
    for path, text in want().items():
        have = open(path, encoding="utf-8").read() if os.path.exists(path) else None
        if "--check" in argv:
            if have != text:
                print("out of sync: " + path)
                bad = 1
        elif have != text:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "w", encoding="utf-8").write(text)
            print("wrote " + path)
    if "--check" in argv and not bad:
        print("agents in sync")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
