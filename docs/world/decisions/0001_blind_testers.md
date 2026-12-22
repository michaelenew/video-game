# 0001 · How a blind tester is kept blind, and how that is proved

**Seat:** rig. **Date:** 2026-12-06. **Plan:** §4d, §9 ("blind testers stop being blind").

## Options
1. **A custom subagent** (`.claude/agents/blind-playtester.md`): `tools:` lists only the play
   tool's MCP name, `omitClaudeMd: true` drops the repository's CLAUDE.md, the play server is
   declared inline in the agent's own `mcpServers` (it exists only while that agent runs).
   Agent files are picked up without restarting the session.
2. **A headless child** (`claude --bare -p --tools "" --strict-mcp-config --mcp-config ...`)
   run from a directory outside the repository. Strongest isolation, but `--bare` needs an
   API key the cloud session does not have.
3. **A Bash-only tester** told not to look. Rejected: Bash reads every file; it is a promise.

## Evidence
Claude Code documentation, read by a researcher 2026-12-06 (sub-agents, cli-reference,
headless, mcp pages). This machine runs Claude Code 2.1.337; `omitClaudeMd` needs 2.1.271+.
The docs call `tools`/`disallowedTools` filters on the tool pool; they do not promise a
guarantee in so many words, so the filter is **trusted only together with an audit**.

## Call
Option 1, with a proof after every run:
- The agent's transcript (`~/.claude/projects/<project>/<session>/subagents/agent-<id>.jsonl`)
  is audited by a script: every `tool_use` name must be the play tool. Anything else voids
  the run's testimony.
- The prompt that starts a tester carries no source, no design text, no playbook: only the
  rig's fixed tester brief (in the repository, so the coordinator can read exactly what was said).
- A fresh agent every time: no memory of earlier runs.

The coordinator verifies by running the same audit script on the transcript, not by trusting
the report.

## What would change it
The first real run's transcript showing a tool other than the play tool, or repository text
(CLAUDE.md, skill listing) injected into the tester's context -> option 2 with a key, or a
separate cloud session with no repository.
