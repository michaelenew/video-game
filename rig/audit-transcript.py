#!/usr/bin/env python3
"""audit-transcript.py: prove (or fail to prove) that a run was blind.

Usage: audit-transcript.py TRANSCRIPT.jsonl [--allow-skills] [--max-prompt N]

A tester is `blind-playtester-N`; its only tool is `mcp__playN__command` (same N, from the
meta agentType). Any other tool, including another slot's, fails.

TRANSCRIPT is a subagent transcript, as Claude Code 2.1.337 writes it:
  ~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl
Next to it are agent-<id>.meta.json (agentType, description) and, usually,
agent-<id>.prefix.json (the tool names the agent was started with).

What the format actually records (learned from real transcripts here):
  - every line is JSON with a `type`: user | assistant | attachment
  - a tool call is a content block {"type":"tool_use","name":...} inside an
    `assistant` line's message.content
  - the initial context is recorded as `attachment` lines: `instructions`
    (the CLAUDE.md files, with their content), `skill_listing`,
    `deferred_tools_delta` (tools reachable through ToolSearch), `environment`
  - the first line is the prompt the agent was given (`rowSource: recorded`)
  - the system prompt itself is NOT recorded (only a hash in prefix.json), so
    "the system prompt contained no repository text" cannot be checked; what
    can be checked is the recorded attachments, the tool list and the prompt.

Exit 0: every check passed. Exit 1: at least one FAIL (the run's testimony is
void). Exit 2: unreadable input.
"""
import json, os, re, sys

SLOTS = (1, 2, 3)
# The one tool a tester may use is mcp__playN__command, and N is the slot in the
# agentType `blind-playtester-N`; any other slot's tool, or any other tool, fails.
PLAY_TOOL = None  # set in main: "mcp__play%d__command" % slot
# The harness adds this to every subagent in cloud sessions: it only hands the
# final report back and reads nothing. Tolerated, but noted.
HANDBACK = "SubagentHandback"
REPO_MARKERS = ["Working in this repository", "CLAUDE.md", "docs/design", "crates/sim",
                "Contents of /"]


# Claude Code copies the starting session's last message into a subagent it spawns, as a
# `queued_command` attachment. In a lead driven by other sessions it is this sentence, which
# tells nothing; in one a person has just written to, it could be that person's words.
FORWARD_EMPTY = "At this point Claude was answered or interrupted in a way not shown here;"
NOT_OVER = "The session is not over: you have played"


def slot_of(atype):
    """The slot N of an agentType `blind-playtester-N` (a plugin prefix before it is
    tolerated), or None. The tool is then `mcp__play<N>__command`, built from the number."""
    m = re.search(r"blind-playtester-(\d+)$", atype or "")
    return int(m.group(1)) if m and int(m.group(1)) in SLOTS else None


def blocks(msg):
    c = (msg or {}).get("content")
    if isinstance(c, str):
        return [{"type": "text", "text": c}]
    return c if isinstance(c, list) else []


def text_of(msg):
    return "\n".join(b.get("text", "") for b in blocks(msg) if isinstance(b, dict) and b.get("type") == "text")


def load_json(path):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def main(argv):
    allow_skills = "--allow-skills" in argv
    max_prompt = 600
    if "--max-prompt" in argv:
        max_prompt = int(argv[argv.index("--max-prompt") + 1])
    args = [a for i, a in enumerate(argv) if not a.startswith("--") and not (i and argv[i - 1] == "--max-prompt")]
    if len(args) != 1:
        sys.stderr.write(__doc__)
        return 2
    path = args[0]
    try:
        lines = [json.loads(l) for l in open(path, encoding="utf-8") if l.strip()]
    except (OSError, ValueError) as e:
        sys.stderr.write("audit: cannot read %s: %s\n" % (path, e))
        return 2

    PLAY_TOOL = None
    fails, warns, notes = [], [], []
    base = path[:-len(".jsonl")] if path.endswith(".jsonl") else path

    meta = load_json(base + ".meta.json")
    pre = load_json(base + ".prefix.json")
    atype = (meta or {}).get("agentType")
    slot = slot_of(atype)
    if slot is None:
        # No usable agentType: the slot is what the agent was STARTED with (exactly one
        # mcp__playN__command). Never the literal `mcp__playN__command`, which no tool is.
        offered = [n for n in ((pre or {}).get("state") or {}).get("toolNames") or []
                   if re.fullmatch(r"mcp__play(\d+)__command", n)]
        if len(offered) == 1:
            slot = int(re.fullmatch(r"mcp__play(\d+)__command", offered[0]).group(1))
            warns.append("agentType `%s` names no slot; slot %d taken from the starting tool list" % (atype, slot))
    PLAY_TOOL = "mcp__play%d__command" % slot if slot else None

    # 1. tool_use names
    used = {}
    for d in lines:
        if d.get("type") == "assistant":
            for b in blocks(d.get("message")):
                if isinstance(b, dict) and b.get("type") == "tool_use":
                    used[b.get("name")] = used.get(b.get("name"), 0) + 1
    print("tool_use names:")
    for n, c in sorted(used.items(), key=lambda kv: str(kv[0])):
        print("  %5d  %s" % (c, n))
    if not used:
        warns.append("the tester made no tool calls at all")
    # 1b. the review strip and forks are the tester's own (backlog item 11: revise an
    # intent from a picture). They leak nothing, so they are noted, never failed; a
    # fork rewinds the walk, which walk-report counts as play, not as time passed.
    for d in lines:
        if d.get("type") != "assistant":
            continue
        for b in blocks(d.get("message")):
            if not (isinstance(b, dict) and b.get("type") == "tool_use"):
                continue
            line = str((b.get("input") or {}).get("line", "")).strip()
            word = line.split()[0] if line.split() else ""
            if word == "fork":
                warns.append("the tester forked the walk (`%s`): a fork rewinds it" % line)
            elif word in ("strip", "note", "shot", "runs"):
                warns.append("the tester used the review strip (`%s`)" % line)
    for n in used:
        if n == HANDBACK:
            warns.append("the tester called %s (harness hand-back, harmless)" % HANDBACK)
        elif PLAY_TOOL is None or n != PLAY_TOOL:
            fails.append("tool_use of `%s` (only `%s` is allowed)" % (n, PLAY_TOOL or "mcp__playN__command, N unknown"))

    # 2. the agent's identity
    if meta is None:
        warns.append("no %s.meta.json: cannot confirm the agent type" % os.path.basename(base))
    else:
        notes.append("agentType=%s model=%s" % (meta.get("agentType"), meta.get("model")))
        if slot_of(atype) is None:
            fails.append("agentType is `%s`, not blind-playtester-N (N in %s)" % (atype, list(SLOTS)))

    # 3. the tools the agent started with
    if pre is None:
        warns.append("no prefix.json: the starting tool list is not recorded for this run")
    else:
        names = (pre.get("state") or {}).get("toolNames") or []
        notes.append("starting toolNames=%s" % names)
        for n in names:
            if n == HANDBACK:
                warns.append("%s was offered (harness hand-back, harmless)" % HANDBACK)
            elif PLAY_TOOL is None or n != PLAY_TOOL:
                fails.append("the agent was started with tool `%s`" % n)
        if PLAY_TOOL and PLAY_TOOL not in names and names:
            warns.append("the play tool is not in the starting tool list")

    # 4. recorded initial context
    seen_att = {}
    for d in lines:
        if d.get("type") != "attachment":
            continue
        a = d.get("attachment") or {}
        t = a.get("type")
        seen_att[t] = seen_att.get(t, 0) + 1
        if t == "instructions":
            files = a.get("files") or []
            if files:
                fails.append("CLAUDE.md-style instructions were loaded: %s" %
                             ", ".join(f.get("path", "?") for f in files))
        elif t == "skill_listing":
            if (a.get("skillCount") or 0) > 0:
                (warns if allow_skills else fails).append(
                    "a skill listing (%s skills) is in the context" % a.get("skillCount"))
        elif t == "deferred_tools_delta":
            if a.get("addedNames"):
                warns.append("deferred tool names were announced to the agent (%d); they are only "
                             "reachable through ToolSearch, which should not be in its tools"
                             % len(a["addedNames"]))
        elif t == "queued_command":
            told = str(a.get("prompt") or "").strip()
            if NOT_OVER in told:
                notes.append("told to play on: %s" % told[:300])
            elif told.startswith(FORWARD_EMPTY) and len(told) < 200:
                notes.append("the harness copied in its empty note about the lead's session (harmless)")
            else:
                fails.append("words from the lead's session were copied to the tester: %s" % told[:300])
        elif t == "edited_text_file":
            warns.append("an edited_text_file attachment (a file's text) is in the context: %s"
                         % a.get("filename", "?"))
    notes.append("attachments recorded: %s" % ", ".join("%s x%d" % kv for kv in sorted(seen_att.items(), key=lambda kv: str(kv[0]))))

    # 5. repository text anywhere the agent could have been told it
    first_prompt = None
    for d in lines:
        if d.get("type") == "user" and d.get("rowSource") == "recorded":
            first_prompt = text_of(d.get("message"))
            break
    if first_prompt is None:
        warns.append("no recorded prompt found")
    else:
        print("\nprompt the tester was given (%d chars):\n---\n%s\n---" % (len(first_prompt), first_prompt))
        if len(first_prompt) > max_prompt:
            fails.append("the prompt is %d chars (limit %d): it must name a scenario and nothing else"
                         % (len(first_prompt), max_prompt))
        for m in REPO_MARKERS:
            if m in first_prompt:
                fails.append("the prompt contains repository text (`%s`)" % m)
    for d in lines:
        if d.get("type") == "attachment" and (d.get("attachment") or {}).get("type") == "instructions":
            continue  # already judged above
        if d.get("type") in ("user", "attachment") and d.get("rowSource") != "recorded":
            blob = json.dumps(d)
            for m in ("Working in this repository",):
                if m in blob:
                    fails.append("`%s` appears in a %s line (uuid %s)" % (m, d.get("type"), d.get("uuid")))
                    break

    print("\nnotes:")
    for n in notes:
        print("  " + n)
    for w in warns:
        print("WARN: " + w)
    for f in fails:
        print("FAIL: " + f)
    print("\nNOT CHECKABLE: the agent's system prompt is not recorded (only a hash), so text "
          "injected there cannot be seen; the verdict covers tools used, tools offered, "
          "recorded context attachments and the prompt.")
    if fails:
        print("\nAUDIT FAILED: this run's testimony is void.")
        return 1
    print("\nAUDIT PASSED" + (" (with warnings)" if warns else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
