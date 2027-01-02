#!/usr/bin/env python3
"""The component catalogue (docs/context/components/): look up, trace, generate, check.

    python3 scripts/components.py find <word>...   # what already exists? (id, aka, what it is, lives)
    python3 scripts/components.py why <id>         # what it needs, what uses it, in both directions
    python3 scripts/components.py gen              # rewrite docs/context/components/README.md
    python3 scripts/components.py check            # the catalogue's hard rules (check-context.py runs this)
    python3 scripts/components.py uncovered [crate...]   # top-level modules no entry covers yet
    python3 scripts/components.py links            # optional report: needs notes that do not hold

One entry per component, a markdown block in docs/context/components/<kind>.md:

    ### heave-plates
    - is: one line of what it is
    - aka: other words a reader would search
    - kind: system            (system creature place scene tool look sound rule data stream)
    - state: BUILT 2026-12-26 ...   (BUILT, PARTLY, ON BRANCH, PAUSED, OWED, PROPOSED, SCRAP, STALE)
    - lives: `crates/sim/src/heave.rs`; [design](../../design/x.md)
    - needs: terrain, aim               (optional planning note; a stream writes `uses:`)
    - try: `cargo run -p game -- --heave`

Read docs/context/components/README.md first. The rules are in MAINTAINING.md.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DIR = os.path.join(ROOT, "docs", "context", "components")
KINDS = ("system", "creature", "place", "scene", "tool", "look", "sound", "rule", "data", "stream")
STATES = ("BUILT", "PARTLY", "ON BRANCH", "PAUSED", "OWED", "PROPOSED", "SCRAP", "STALE")
SOFT = "docs/context/components/README.md"
EXCUSED = re.compile(r"branch|removed|deleted|not merged|unmerged|planned|owed|proposed|gone|missing", re.I)
FIELD = re.compile(r"^- ([a-z ]+):\s*(.*)$")
ID = re.compile(r"^[a-z0-9][a-z0-9-]*$")


def files():
    if not os.path.isdir(DIR):
        return []
    return sorted(
        os.path.join(DIR, f) for f in os.listdir(DIR) if f.endswith(".md") and f != "README.md" and not f.startswith(("_", "index-"))
    )


def parse():
    """{id: entry}, and the faults found while reading."""
    out, bad = {}, []
    for path in files():
        rel = os.path.relpath(path, ROOT)
        cur = None
        for n, line in enumerate(open(path, encoding="utf-8").read().split("\n"), 1):
            m = re.match(r"^### (\S+)\s*$", line)
            if m:
                cur = {"id": m.group(1), "file": os.path.basename(path), "line": n, "rel": rel}
                if not ID.match(cur["id"]):
                    bad.append(f"{rel}:{n}: bad id {cur['id']!r} (lowercase, digits, hyphens)")
                if cur["id"] in out:
                    bad.append(f"{rel}:{n}: duplicate id {cur['id']} (also {out[cur['id']]['rel']}:{out[cur['id']]['line']})")
                out[cur["id"]] = cur
                continue
            f = FIELD.match(line)
            if f and cur is not None:
                cur[f.group(1).strip()] = f.group(2).strip()
    return out, bad


def ids(text):
    """Component ids named in a needs / used by line: the leading word of each item, items split on commas and
    semicolons outside parentheses (so `(conceptual: a, b)` annotations may contain either)."""
    items, depth, cur = [], 0, ""
    for ch in text or "":
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth = max(0, depth - 1)
        if ch in ",;" and depth == 0:
            items.append(cur)
            cur = ""
        else:
            cur += ch
    items.append(cur)
    found = []
    for item in items:
        item = item.strip().strip("`")
        if item:
            found.append(re.split(r"[\s(]", item)[0].strip("`"))
    return found


def notes(text):
    """(id, annotation) for each item of a needs / used by line; annotation is the text inside its parentheses."""
    out, depth, cur = [], 0, ""
    parts = []
    for ch in text or "":
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth = max(0, depth - 1)
        if ch in ",;" and depth == 0:
            parts.append(cur)
            cur = ""
        else:
            cur += ch
    parts.append(cur)
    for item in parts:
        item = item.strip().strip("`")
        if item:
            m = re.search(r"\((.*)\)", item)
            out.append((re.split(r"[\s(]", item)[0].strip("`"), m.group(1) if m else ""))
    return out


def pointers(text):
    paths = [re.sub(r":\d+(-\d+)?$", "", p).rstrip(".,;:") for p in re.findall(r"`([^`\s]+)`", text or "")]
    links = re.findall(r"\]\(([^)\s#]+)", text or "")
    return paths, links


def norm(p):
    p = p.rstrip("/")
    return p[:-3] if p.endswith(".rs") else p


def modules():
    """Top-level modules: crates/<c>/src/<stem>, .rs file and directory of one stem being one module."""
    found = set()
    base = os.path.join(ROOT, "crates")
    for c in sorted(os.listdir(base)):
        src = os.path.join(base, c, "src")
        if os.path.isdir(src):
            for e in os.listdir(src):
                if e in ("lib.rs", "main.rs", "mod.rs") or e.startswith("."):
                    continue
                if os.path.isdir(os.path.join(src, e)) or e.endswith(".rs"):
                    found.add(f"crates/{c}/src/{norm(e)}")
    return sorted(found)


def uncovered(entries):
    lives = set()
    for e in entries.values():
        for p in pointers(e.get("lives", ""))[0]:
            lives.add(norm(p))
    out = []
    for m in modules():
        if not any(l == m or l.startswith(m + "/") or m.startswith(l + "/") for l in lives):
            out.append(m)
    return out


def check(quiet=False):
    entries, bad = parse()
    for e in entries.values():
        where = f"{e['rel']}:{e['line']} {e['id']}"
        if not e.get("is"):
            bad.append(f"{where}: no `is` line")
        kind = e.get("kind")
        if kind not in KINDS:
            bad.append(f"{where}: kind {kind!r} is not one of {', '.join(KINDS)}")
        stem = os.path.splitext(e["file"])[0]
        if kind in KINDS and stem != kind and not re.fullmatch(re.escape(kind) + r"-[a-z0-9]+", stem):
            bad.append(f"{where}: kind {kind} belongs in components/{kind}.md (or {kind}-<part>.md), not {e['file']}")
        state = e.get("state", "")
        if not any(state.startswith(s) for s in STATES):
            bad.append(f"{where}: state must start with one of {', '.join(STATES)}: {state[:40]!r}")
        paths, links = pointers(e.get("lives", ""))
        if not paths and not links and not EXCUSED.search(e.get("lives", "") + state):
            bad.append(f"{where}: no `lives` pointer")
        excused = bool(EXCUSED.search(e.get("lives", "") + " " + state))
        for p in paths:
            if p.startswith(("crates/", "docs/", "scripts/", "rig/", "art/", ".claude/")) and not re.search(r"[<>*{}$|]|\.\.\.", p):
                if not os.path.exists(os.path.join(ROOT, p)) and not excused:
                    bad.append(f"{where}: lives path does not exist: {p}")
        for l in links:
            if not re.match(r"[a-z]+:", l) and not os.path.exists(os.path.normpath(os.path.join(DIR, l))) and not excused:
                bad.append(f"{where}: lives link leads nowhere: {l}")
        if "used by" in e:
            bad.append(f"{where}: no hand-written `used by`: `needs`/`uses` are optional planning notes written on the user; `why {e['id']}` shows who names it")
    if entries:
        want = generated(entries)
        for name, text in want.items():
            if current(name) != text:
                bad.append(f"docs/context/components/{name}: stale: run python3 scripts/components.py gen")
        for name in {f for f in os.listdir(DIR) if f.startswith("index-")} - set(want):
            bad.append(f"docs/context/components/{name}: no longer generated: delete it")
    gap = uncovered(entries) if entries else []
    for m in gap[:12]:
        bad.append(
            f"components: {m} has no component entry. Add one in the same commit: copy the template in "
            "docs/context/components/README.md into docs/context/components/<kind>.md (system.md for rules and machinery, "
            "look.md for drawing, tool.md for tools, creature.md, place.md, data.md ...; a new part file <kind>-<part>.md "
            f"is fine), with `- lives: `{m}``, its own `- state:`, `- is:` (what it does, and what it could support) and `- state:`; then `python3 scripts/components.py gen`."
        )
    if len(gap) > 12:
        bad.append(f"components: ... and {len(gap) - 12} more modules with no entry (`python3 scripts/components.py uncovered`)")
    return bad, len(entries)


def current(name):
    try:
        return open(os.path.join(DIR, name), encoding="utf-8").read()
    except OSError:
        return ""


HEAD = """# Components: what each piece of the game is, what it could support

**Before you build anything, read the list and search it:** `python3 scripts/components.py find <word>` (names, aka
words, what it does, where it lives). The list is one page a kind, read top to bottom: [system](index-system.md),
[creature](index-creature.md), [place](index-place.md), [scene](index-scene.md), [tool](index-tool.md),
[look](index-look.md), [sound](index-sound.md), [rule](index-rule.md), [data](index-data.md),
[stream](index-stream.md). **When you make a piece, add its entry in the same commit:** what it does and what it could
support, in plain high-level words. The owner (2027-01-02): modules are added far more often than they are changed, an entry
should seldom need touching, and the links are only an admin tool; "clear centralized descriptions of each module" are what
solve the problem. See [the owner's direction](../intent/components.md), [the proposal](../intent/components-proposal.md) and
[MAINTAINING.md](../MAINTAINING.md#the-component-catalogue).

**One entry** (a block in `components/<kind>.md`, one line per field, ids lowercase-with-hyphens):

    ### heave-plates
    - is: two plain sentences: what it does, and what it could support or why it is worth a look (no file names)
    - aka: the other words a reader would search (every naming trap: quarry = pass breaker = the tail)
    - kind: system
    - state: BUILT (the word, and one short clause only if it saves a search: a branch, what is owed)
    - lives: `crates/sim/src/heave.rs`; [design](../../design/exploration/0046_ground_that_breaks.md)
    - needs: terrain-queries   (optional planning note: what to know exists before building on it; never checked)
    - via: (optional) a name code reaches it by, for the `links` report
    - try: the command or test that shows it

**Kinds:** system (rules and machinery), creature, place, scene (a staged sequence or film), tool (something that makes or
checks other things), look (how something is drawn), sound, rule (a standing constraint with a test), data (tables and
baked sets), stream (a workstream: a player outcome). **States:** BUILT, PARTLY, ON BRANCH, PAUSED, OWED, PROPOSED, SCRAP,
STALE. **What fails the gate:** an entry with no id, kind, state or `is`; a `lives` pointer that leads nowhere; a top-level
module (`crates/*/src/<name>`) with no entry; a hand-written `used by`. Links never fail it; `python3 scripts/components.py
links` reports the ones that do not hold, and `why <id>` shows who names an entry.
"""


def short_state(e):
    state = e.get("state", "")
    return "ON BRANCH" if state.startswith("ON BRANCH") else state.split(" ")[0].strip(".,;:(")


def generated(entries):
    """{file name: text}: README.md (the head and one line per kind) and index-<kind>.md pages."""
    out, rows = {}, []
    for kind in KINDS:
        mine = sorted((e for e in entries.values() if e.get("kind") == kind), key=lambda e: e["id"])
        if not mine:
            continue
        lines = [f"# Components: {kind} ({len(mine)})", "",
                 f"One line per `{kind}` entry, generated by `python3 scripts/components.py gen`: id (state): what it is. "
                 "The entry (aka, where it lives, what to know first) is behind the id. [All kinds](README.md).", ""]
        for e in mine:
            lines.append(f"- [{e['id']}]({e['file']}#{e['id']}) ({short_state(e)}): {e.get('is', '')}")
        out[f"index-{kind}.md"] = "\n".join(lines) + "\n"
        rows.append(f"| [{kind}](index-{kind}.md) | {len(mine)} |")
    out["README.md"] = (HEAD.rstrip("\n") + f"\n\n_Generated by `python3 scripts/components.py gen` from {len(entries)} entries: do not edit._\n\n"
                        + "| Kind | Entries |\n| --- | --- |\n" + "\n".join(rows) + "\n")
    return out


def cmd_gen():
    entries, bad = parse()
    want = generated(entries)
    for name in sorted(f for f in os.listdir(DIR) if f.startswith("index-") and f not in want):
        os.remove(os.path.join(DIR, name))
    for name, text in want.items():
        open(os.path.join(DIR, name), "w", encoding="utf-8").write(text)
    print(f"wrote {len(want)} pages in docs/context/components/: {len(entries)} entries" + (f"; {len(bad)} faults" if bad else ""))
    return 0


def users(entries, i):
    inv = []
    for o in entries.values():
        if i in ids(o.get("needs", "")) + ids(o.get("uses", "")):
            inv.append((o["id"], "needs it"))
    return inv


def cmd_find(words):
    entries, _ = parse()
    hits = []
    for e in entries.values():
        hay = " ".join([e["id"], e.get("is", ""), e.get("aka", ""), e.get("lives", "")]).lower()
        if all(w.lower() in hay for w in words):
            hits.append(e)
    if not hits:
        print("nothing listed for: " + " ".join(words) + "  (if it exists, add its entry)")
        return 1
    for e in sorted(hits, key=lambda e: e["id"]):
        print(f"{e['id']}  [{e.get('kind')}, {e.get('state', '')[:40]}]  {e.get('is', '')}\n    lives: {e.get('lives', '')}")
    return 0


def cmd_why(i):
    entries, _ = parse()
    if i not in entries:
        print(f"no entry {i}")
        return 1
    e = entries[i]
    print(f"{i} [{e.get('kind')}] {e.get('state', '')}\n  is: {e.get('is', '')}")
    print("  needs: " + (", ".join(ids(e.get("needs", "")) + ids(e.get("uses", ""))) or "nothing"))
    u = users(entries, i)
    print("  used by: " + (", ".join(f"{x}" + ("" if how == "needs it" else " (declared)") for x, how in u) or "nothing listed"))
    return 0


def rs_files(e):
    """The .rs files an entry's `lives` names (a directory: every .rs under it)."""
    found = []
    for p in pointers(e.get("lives", ""))[0]:
        full = os.path.join(ROOT, p)
        if p.endswith(".rs") and os.path.isfile(full):
            found.append(p)
        elif os.path.isdir(full):
            for d, _, fs in os.walk(full):
                found += [os.path.relpath(os.path.join(d, f), ROOT) for f in fs if f.endswith(".rs")]
    return sorted(set(found))


def mod_names(e):
    """Names another file would use to reach this entry's code: `crate`-relative stems and dir names."""
    names = set()
    for p in pointers(e.get("lives", ""))[0]:
        parts = p.split("/")
        if len(parts) >= 4 and parts[0] == "crates" and parts[2] == "src":
            names.add((parts[1], norm(parts[3])))
    return names


_BODY = {}


def body(path):
    if path not in _BODY:
        try:
            _BODY[path] = open(os.path.join(ROOT, path), encoding="utf-8").read()
        except OSError:
            _BODY[path] = ""
    return _BODY[path]


def reach_keys(e):
    """How other code names this entry's module: ('one', stem) or ('two', a, b), from its `lives` .rs paths (the
    deepest path under src/ they name) and its `via:` hints (`stem` or `a::b`: for a name the paths do not give)."""
    keys = set()
    for p in pointers(e.get("lives", ""))[0]:
        parts = p.split("/")
        if len(parts) >= 4 and parts[0] == "crates" and parts[2] == "src" and (p.endswith(".rs") or os.path.isdir(os.path.join(ROOT, p))):
            path = [norm(x) for x in parts[3:] if norm(x) != "mod"]
            if len(path) == 1:
                keys.add(("one", path[0]))
            elif len(path) >= 2:
                keys.add(("two", path[0], path[1]))
    for h in re.split(r"[;,]", e.get("via", "")):
        h = h.strip().strip("`")
        if "::" in h:
            x, y = h.split("::")[:2]
            keys.add(("two", x, y))
        elif h:
            keys.add(("one", h))
    return keys


_TOK = {}


def tokens(path):
    """Names a file reaches for: every `a::b` pair, every first `a::`, every `use a`."""
    if path not in _TOK:
        t = body(path)
        pairs = set(re.findall(r"\b(\w+)::(?=(\w+))", t))
        _TOK[path] = (pairs, {a for a, _ in pairs}, set(re.findall(r"\buse\s+(?:\w+::)?(\w+)", t)))
    return _TOK[path]


def has_evidence(u, p):
    """True / False: the user's .rs files name the provider's module; None: nothing to judge (no code on the user's
    side, or the two share files)."""
    fu, fp = rs_files(u), rs_files(p)
    if not fu or set(fu) & set(fp):
        return None
    keys = reach_keys(p)
    if not keys:
        return False
    for f in fu:
        pairs, firsts, uses = tokens(f)
        for k in keys:
            if (k[0] == "one" and (k[1] in firsts or k[1] in uses)) or (k[0] == "two" and (k[1], k[2]) in pairs):
                return True
    return False


def evidence_faults(entries):
    """A bare `needs`/`uses` id on an entry with code must be a link the code shows; else it is a design link, or
    the entry names how the code reaches it (`via:`)."""
    bad = []
    for u in entries.values():
        for field in ("needs", "uses"):
            for i, note in notes(u.get(field, "")):
                p = entries.get(i)
                if p is not None and not note and has_evidence(u, p) is False:
                    bad.append(f"{u['rel']}:{u['line']} {u['id']}: `{field}` {i} is a code link but the code never names it: "
                               f"write `{i} (design: why; source)`, drop it, or add `- via: crate::module` to {i}'s entry")
    return bad


def cmd_links():
    """The optional report on `needs`/`uses` notes: a bare id the code never names, an id with no entry, a design note
    with no source. Links are planning notes for picking up a workstream; nothing here fails the gate."""
    entries, _ = parse()
    bad = evidence_faults(entries)
    for e in entries.values():
        for field in ("needs", "uses"):
            for i, note in notes(e.get(field, "")):
                if i and i not in entries and i not in ("none", "nothing", "-"):
                    bad.append(f"{e['rel']}:{e['line']} {e['id']}: `{field}` names {i!r}, which has no entry")
                elif note.startswith("design") and ";" not in note:
                    bad.append(f"{e['rel']}:{e['line']} {e['id']}: `{field}` {i}: a design note names its source")
    for b in bad:
        print(b)
    print(f"components: {len(bad)} link notes that do not hold (optional planning notes: a report, never a failure)")
    return 0


def main(argv):
    if argv and argv[0] == "uncovered":
        entries, _ = parse()
        for m in uncovered(entries):
            if not argv[1:] or any(m.startswith(f"crates/{c}/") for c in argv[1:]):
                print(m)
        return 0
    if argv and argv[0] == "links":
        return cmd_links()
    if not argv or argv[0] not in ("find", "why", "gen", "check"):
        sys.stdout.write(__doc__)
        return 2
    cmd, rest = argv[0], argv[1:]
    if cmd == "gen":
        return cmd_gen()
    if cmd == "find" and rest:
        return cmd_find(rest)
    if cmd == "why" and len(rest) == 1:
        return cmd_why(rest[0])
    if cmd == "check":
        bad, n = check()
        for b in bad:
            print(b)
        print(f"components: {'FAIL' if bad else 'PASS'}: {n} entries, {len(bad)} faults")
        return 1 if bad else 0
    sys.stdout.write(__doc__)
    return 2


if __name__ == "__main__":
    try:
        code = main(sys.argv[1:])
        sys.stdout.flush()
    except BrokenPipeError:
        # `find ... | head` closes the pipe early: not an error.
        try:
            sys.stdout = open(os.devnull, "w")
        except OSError:
            pass
        code = 0
    sys.exit(code)
