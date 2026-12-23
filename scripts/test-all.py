#!/usr/bin/env python3
"""test-all: the whole test suite, as many test programs at once as there are
cores, the longest first.

    scripts/test-all.py                     # every crate, release
    scripts/test-all.py -p sim -p view      # cargo's own package arguments
    scripts/test-all.py --only combat,feel  # only the programs so named
    scripts/test-all.py --slowest 20        # how many slow programs to print
    scripts/test-all.py --not-timed         # leave out the tests that read a clock
    scripts/test-all.py --timed             # only those, one at a time

`cargo test` runs its 300 test programs one after another, and most hold one
long test, so three cores of four sat idle for an hour (2026-12-22). This asks
cargo to build them, then runs the same programs itself, each exactly as
`cargo test` would (its package's directory, its own threads), so no test
means anything different here. cargo-nextest was tried and measured against
it: one process a test pays for the world's making once a test, not once a
program, and it is a five-minute install in every new container.

The tests that read a clock (TIMED) are kept out of the crowd and run after it,
alone. A program's output is printed only if it fails. What each took is kept
in target/test-times.json, which is what "longest first" is read from.
Exit status: 0 only if everything built, ran and passed.
"""
import json, os, re, resource, subprocess, sys, threading, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# A clock is read in these: a busy machine fails them, so they run alone. The
# same three names scripts/versus-check.sh keeps apart, and for its reason.
TIMED = ("a_frame_of_simulation_fits_its_budget",
         "the_worst_rollback_fits_inside_one_frame",
         "a_rendered_frame_of_view_work_fits_its_budget")


def machine():
    """(processor-seconds used, taken by the host for others) since the machine
    started, all cores together; zeros where there is no /proc/stat."""
    try:
        with open("/proc/stat") as f:
            v = [int(x) / os.sysconf("SC_CLK_TCK") for x in f.readline().split()[1:9]]
        return v[0] + v[1] + v[2] + v[5] + v[6], v[7]
    except (OSError, ValueError, IndexError):
        return 0.0, 0.0


def tests_used():
    r = resource.getrusage(resource.RUSAGE_CHILDREN)
    return r.ru_utime + r.ru_stime


def main():
    args, only, slowest, jobs = sys.argv[1:], None, 10, os.cpu_count() or 4
    args_given = list(args)
    crowd_too, timed_too = True, True
    cargo = []
    while args:
        a = args.pop(0)
        if a in ("-h", "--help"):
            print(__doc__)
            return 0
        if a == "--only":
            only = set(args.pop(0).split(","))
        elif a == "--slowest":
            slowest = int(args.pop(0))
        elif a == "--not-timed":
            timed_too = False
        elif a == "--timed":
            crowd_too, only = False, {"budget"}
        elif a == "--jobs":
            jobs = int(args.pop(0))
        else:
            cargo.append(a)
    if not any(a in ("-p", "--package", "--workspace") for a in cargo):
        cargo.append("--workspace")
    # `--workspace` with names builds everything and runs those: which crates
    # are named decides which features their libraries are built with, so
    # after a whole build, asking for a few programs would compile more.
    if only and "--workspace" not in args_given:
        for name in sorted(only):
            cargo += ["--test", name]

    os.chdir(ROOT)
    t0 = time.time()
    build = [os.path.join(ROOT, "scripts", "cargo.sh"), "test", "--release", "--no-run", "--message-format=json-render-diagnostics"] + cargo
    p = subprocess.Popen(build, stdout=subprocess.PIPE, text=True)
    programs = []
    for line in p.stdout:
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("reason") == "compiler-artifact" and m["profile"]["test"] and m.get("executable"):
            home = os.path.dirname(m["manifest_path"])
            kind = m["target"]["kind"][0]
            name = "%s %s" % (os.path.basename(home), m["target"]["name"] if kind == "test" else
                              "(%s %s)" % (kind, m["target"]["name"]))
            programs.append((name, m["executable"], home))
    if p.wait() != 0:
        print("test-all: FAIL: the tests do not build", file=sys.stderr)
        return 1
    if only:
        programs = [q for q in programs if q[0].split(" ")[-1] in only]
    built = time.time() - t0
    print("test-all: %d test programs built in %.0f s" % (len(programs), built), flush=True)

    kept = os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "test-times.json")
    try:
        with open(kept) as f:
            times = json.load(f)
    except (OSError, ValueError):
        times = {}
    # What has never been timed goes early: it may be long.
    programs.sort(key=lambda q: -times.get(q[0], 1000))

    lock, failed = threading.Lock(), []
    count = {"passed": 0, "failed": 0, "ignored": 0}
    took = {}

    def run(program, extra):
        name, exe, home = program
        t = time.time()
        r = subprocess.run([exe] + extra, cwd=home, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, text=True, errors="replace",
                           env=dict(os.environ, CARGO_MANIFEST_DIR=home))
        dt = time.time() - t
        results = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", r.stdout)
        with lock:
            took[name] = took.get(name, 0) + dt
            for a, b, c in results:
                count["passed"] += int(a)
                count["failed"] += int(b)
                count["ignored"] += int(c)
            # A program that died without a result has failed too.
            if r.returncode != 0 or not results:
                failed.append(name)
                print("---- FAILED %s (exit %d) ----\n%s" % (name, r.returncode, r.stdout[-20000:]), flush=True)

    apart = [a for t in TIMED for a in ("--skip", t)]
    t1 = time.time()
    used0, (busy0, taken0) = tests_used(), machine()
    queue = list(programs) if crowd_too else []

    def hand():
        while True:
            with lock:
                if not queue:
                    return
                q = queue.pop(0)
            run(q, apart)

    hands = [threading.Thread(target=hand) for _ in range(jobs)]
    for h in hands:
        h.start()
    for h in hands:
        h.join()
    crowd = time.time() - t1
    used, (busy, taken) = tests_used() - used0, machine()
    if crowd_too:
        times.update(took)
    t2 = time.time()
    for q in programs:
        if timed_too and q[0].endswith(" budget"):
            run(q, list(TIMED))
    alone = time.time() - t2

    os.makedirs(os.path.dirname(kept), exist_ok=True)
    with open(kept, "w") as f:
        json.dump(times, f, indent=0, sort_keys=True)
    print("slowest programs:")
    for name in sorted(took, key=lambda n: -took[n])[:slowest]:
        print("  %6.1f s  %s" % (took[name], name))
    if crowd_too:
        # Why one run takes longer than another. More processor-seconds for
        # the same tests is slower cores (1325 and 1657 for one build, ten
        # minutes apart, nothing else running: docs/world/budgets/build.md);
        # the second figure is work beside them, lint and the browser check.
        print("test-all: in those %.0f s on %d cores the tests used %.0f processor-seconds, "
              "everything else here %.0f, and the host kept back %.0f"
              % (crowd, os.cpu_count() or 0, used, max(0.0, busy - busy0 - used), taken - taken0))
    ok = not failed and count["failed"] == 0
    print("test-all: %s: %d passed, %d failed, %d ignored in %d programs; build %.0f s, run %.0f s, timed alone %.0f s"
          % ("PASS" if ok else "FAIL", count["passed"], count["failed"], count["ignored"], len(programs),
             built, crowd, alone))
    for name in failed:
        print("  failed: " + name)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
