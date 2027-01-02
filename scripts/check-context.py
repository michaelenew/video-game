#!/usr/bin/env python3
"""Checks that the context index (docs/context/) still points at things that exist.

    python3 scripts/check-context.py

Fails on: a markdown link that leads nowhere; a backticked repository path that
does not exist (unless its line, or its page's heading, says the thing is
on a branch, removed or planned); a page no other page links to; a page over 220 lines. It reads files
only, so it is safe to run beside a build. docs/context/MAINTAINING.md says
when and why. gate.sh runs it.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CTX = os.path.join(ROOT, "docs", "context")
TOPS = ("crates/", "docs/", "scripts/", "rig/", "art/", ".claude/", ".github/")
# A line that says the thing is not on this checkout may name a path that is not here.
EXCUSED = re.compile(
    r"branch|origin/|removed|deleted|not on the (working )?line|not merged|unmerged|"
    r"planned|owed|proposed|gone|commit `?[0-9a-f]{7,}|missing|does not exist",
    re.I,
)
LIMIT = 220


def pages():
    for d, _, fs in os.walk(CTX):
        for f in sorted(fs):
            if f.endswith(".md"):
                yield os.path.join(d, f)


def main():
    bad = []
    linked = set()
    all_pages = list(pages())
    for page in all_pages:
        rel = os.path.relpath(page, ROOT)
        lines = open(page, encoding="utf-8").read().split("\n")
        if len(lines) > LIMIT:
            bad.append(f"{rel}: {len(lines)} lines, over {LIMIT}: move a section to a deeper page")
        # A page whose heading says it describes a branch may name paths only that branch has.
        on_branch = bool(re.search(r"branch|unmerged|not merged", "\n".join(lines[:6]), re.I))
        for n, line in enumerate(lines, 1):
            for m in re.finditer(r"\]\(([^)\s]+)\)", line):
                t = m.group(1).split("#")[0]
                if not t or re.match(r"[a-z]+:", t):
                    continue
                p = os.path.normpath(os.path.join(os.path.dirname(page), t))
                if not os.path.exists(p):
                    bad.append(f"{rel}:{n}: link leads nowhere: {m.group(1)}")
                elif p.endswith(".md"):
                    linked.add(p)
            if on_branch or EXCUSED.search(line):
                continue
            for m in re.finditer(r"`([^`\s]+)`", line):
                t = m.group(1).rstrip(".,;:")
                t = re.sub(r":\d+(-\d+)?$", "", t)
                if not t.startswith(TOPS) or re.search(r"[<>*{}$|]|\.\.\.|…", t):
                    continue
                if not os.path.exists(os.path.join(ROOT, t)):
                    bad.append(f"{rel}:{n}: path does not exist: {t}")
    top = os.path.join(CTX, "README.md")
    for page in all_pages:
        if page != top and page not in linked:
            bad.append(f"{os.path.relpath(page, ROOT)}: no page links to it")
    # The component catalogue's own rules (scripts/components.py).
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import components

    more, _ = components.check(hard_modules=os.environ.get("COMPONENTS_HARD") == "1")
    bad += more
    for b in bad:
        print(b)
    print(f"check-context: {'FAIL' if bad else 'PASS'}: {len(all_pages)} pages, {len(bad)} faults")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
