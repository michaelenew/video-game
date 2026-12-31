#!/usr/bin/env python3
"""test-all: the whole test suite, as many test programs at once as there are
cores, the longest first.

    scripts/test-all.py                     # every crate, release
    scripts/test-all.py -p sim -p view      # cargo's own package arguments
    scripts/test-all.py --only combat,feel  # build only these integration tests
    scripts/test-all.py --jobs 2           # at most two parallel programs
    scripts/test-all.py --slowest 20        # how many slow programs to print
    scripts/test-all.py --not-timed         # omit the three advisory timing tests
    scripts/test-all.py --timed             # only the three advisory tests
    scripts/test-all.py --changed           # reuse eligible previous passes

`cargo test` runs its test programs one after another, and most hold one
long test, so three cores of four sat idle for an hour (2026-12-22). This asks
cargo to build them, then runs the same programs itself, each exactly as
`cargo test` would (its package's directory, its own threads), so no test
means anything different here. cargo-nextest was tried and measured against
it: one process a test pays for the world's making once a test, not once a
program, and it is a five-minute install in every new container.

`--changed` leaves out a test program that is **the same file, to the byte, as
one that passed on this machine** (2026-12-24): the compiler makes the same
program of the same source, everything it calls is inside it, and these tests
are pure, so running it again can only say the same. After a change to the
simulation that is nearly nothing; after a mended test, a merge of drawings or
of pages, it is nearly everything. Never left out: a program whose own source
opens a file, runs another program, or reads the date or an environment
variable it does not plainly name (OUTSIDE; what a named one is set to is kept
with the pass), and the tests of a program built with the commit's name in it,
which is another file each time. Only a pass is kept, in target/test-passed.json,
with a digest of every data file in the repository: change one and all of it
is run. The last line says how many were left out, and `scripts/gate.sh` takes
GATE_ALL=1 to run every one.

The required sim budget and view swarm programs run after the parallel
tests, one at a time, even with --changed or --not-timed. TIMED selects
the three separate checks the gate reports as advisory. This script still
fails if any selected test fails. A minute-long wait reports progress.
Only failures print individual test output. Times live
in target/test-times.json, which is what "longest first" is read from.
Exit status: 0 only if everything built, ran and passed.
"""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
import hashlib, json, os, re, resource, subprocess, sys, tempfile, threading, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# A clock is read in these: a busy machine fails them, so they run alone. The
# same three names scripts/versus-check.sh keeps apart, and for its reason.
TIMED = ("a_frame_of_simulation_fits_its_budget",
         "the_worst_rollback_fits_inside_one_frame",
         "a_rendered_frame_of_view_work_fits_its_budget")


# These programs also contain blocking frame limits. Run them separately
# after the other required tests finish. Keep their failures in the required
# run, including with --not-timed. Recheck them even on a warm --changed run.
SERIAL = {"sim budget", "view swarm"}


# What a test may not do and still be left out: look at anything outside itself.
# A stopwatch is not on the list: it times what is printed, and the tests that
# are about time are TIMED. An environment variable asked for by name is not
# either: what it is set to is kept with the pass (NAMED).
OUTSIDE = re.compile(r"\bfs::|File::open|read_to_string|read_dir|std::process|Command::new"
                     r"|env::(args|temp_dir)|env::var(_os)?\((?!\")|SystemTime|TcpStream|UdpSocket")
NAMED = re.compile(r"env::var(?:_os)?\(\"(\w+)\"\)")


def digest(path):
    h = hashlib.blake2b(digest_size=16)
    with open(path, "rb") as f:
        while block := f.read(1 << 20):
            h.update(block)
    return h.hexdigest()


def data_digest():
    """Of every tracked file that is neither source nor prose, as it is on disk:
    what a library may read while a test runs, and the compiler's name."""
    h = hashlib.blake2b(digest_size=16)
    names = subprocess.run(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                           stdout=subprocess.PIPE, check=True).stdout.split(b"\0")
    for name in sorted(names):
        if not name or name.endswith((b".rs", b".md")) or name.startswith(b"docs/"):
            continue
        if os.path.isfile(name):
            h.update(name + b"\0" + digest(name).encode())
    h.update(subprocess.run(["rustc", "-vV"], stdout=subprocess.PIPE).stdout)
    return h.hexdigest()


def settings_of(name, home, src):
    """None if this program's own source looks at anything but itself;
    otherwise what the environment variables it names are set to. A program of
    a crate's own tests is asked of all that crate."""
    settings = {}
    files = [src]
    if "(" in name:
        files = [os.path.join(d, f) for d, _, fs in os.walk(os.path.join(home, "src")) for f in fs
                 if f.endswith(".rs")]
    else:
        beside = os.path.dirname(src)
        with open(src, encoding="utf-8") as f:
            for m in re.findall(r"^\s*(?:pub )?mod (\w+);", f.read(), re.M):
                files += [os.path.join(beside, m + ".rs"), os.path.join(beside, m, "mod.rs")]
    for f in files:
        if os.path.isfile(f):
            with open(f, encoding="utf-8") as g:
                text = g.read()
            if OUTSIDE.search(text):
                return None
            for v in NAMED.findall(text):
                if v in os.environ:
                    settings[v] = os.environ[v]
    return "".join(" %s=%s" % kv for kv in sorted(settings.items()))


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


@contextmanager
def progress(describe):
    """Stay quiet on short checks. The gate forwards these lines live."""
    done = threading.Event()
    start = time.monotonic()

    def report():
        while not done.wait(60):
            print("test-all: progress %.0f s, %s" % (time.monotonic() - start, describe()), flush=True)

    monitor = threading.Thread(target=report, daemon=True)
    monitor.start()
    try:
        yield
    finally:
        done.set()
        monitor.join()


def save(path, values):
    """An interrupted checkpoint must leave the last complete cache readable."""
    fd, tmp = tempfile.mkstemp(dir=os.path.dirname(path))
    try:
        with os.fdopen(fd, "w") as f:
            json.dump(values, f, indent=0, sort_keys=True)
        os.replace(tmp, path)
    finally:
        if os.path.exists(tmp):
            os.unlink(tmp)


def main():
    args, only, slowest, jobs = sys.argv[1:], None, 10, os.cpu_count() or 4
    crowd_too, timed_too, changed = True, True, False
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
        elif a == "--changed":
            changed = True
        elif a == "--jobs":
            jobs = int(args.pop(0))
        else:
            cargo.append(a)
    if jobs < 1:
        print("test-all: --jobs must be positive", file=sys.stderr)
        return 2
    if not crowd_too and (not timed_too or only != {"budget"}):
        print("test-all: --timed requires the advisory budget tests", file=sys.stderr)
        return 2
    if not any(a in ("-p", "--package", "--workspace") for a in cargo):
        cargo.append("--workspace")
    # Select packages (and their shared features) as before, but only link
    # the requested integration tests. Cargo finds every target of a given
    # name across those packages, including the three named "budget".
    if only:
        for name in sorted(only):
            cargo += ["--test", name]

    os.chdir(ROOT)
    t0 = time.time()
    build = [os.path.join(ROOT, "scripts", "cargo.sh"), "test", "--release", "--no-run", "--message-format=json-render-diagnostics"] + cargo
    with progress(lambda: "building test programs"):
        p = subprocess.Popen(build, stdout=subprocess.PIPE, text=True)
        programs, sources = [], {}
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
                sources[name] = m["target"]["src_path"]
        if p.wait() != 0:
            print("test-all: FAIL: the tests do not build", file=sys.stderr)
            return 1
    if only:
        programs = [q for q in programs if q[0].split(" ")[-1] in only]
        missing = only.difference(q[0].split(" ")[-1] for q in programs)
        if missing:
            print("test-all: no test program for " + ", ".join(sorted(missing)), file=sys.stderr)
            return 1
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

    # What passed here already, and is the same file still.
    passed_file = os.path.join(os.path.dirname(kept), "test-passed.json")
    try:
        with open(passed_file) as f:
            passed = json.load(f)
    except (OSError, ValueError):
        passed = {}
    digests, left_out = {}, []
    if crowd_too:
        data = data_digest()
        if passed.get("data") != data:
            passed = {"data": data}
        for name, exe, home in programs:
            settings = settings_of(name, home, sources[name])
            if settings is not None and name not in SERIAL:
                digests[name] = digest(exe) + settings
        if changed:
            left_out = [q[0] for q in programs if passed.get(q[0]) == digests.get(q[0], "none")]
    crowd_programs = [q for q in programs if q[0] not in left_out]

    lock, failed = threading.Lock(), []
    count = {"passed": 0, "failed": 0, "ignored": 0}
    took, running = {}, {}

    def checkpoint():
        # Never turn an abandoned, failed or unstarted program into a pass.
        for name, _, _ in crowd_programs:
            passed.pop(name, None)
            if name in took and name not in failed and name in digests:
                passed[name] = digests[name]
        save(passed_file, passed)

    def status():
        with lock:
            try:
                checkpoint()
            except OSError as error:
                print("test-all: could not save progress:", error, file=sys.stderr)
            now = time.monotonic()
            active = ["%s %.0f s" % (name, now - start)
                      for name, start in list(running.items())[:4]]
            if len(running) > 4:
                active.append("+%d others" % (len(running) - 4))
            return "%d/%d required programs complete, %d failed, running %s" % (
                len(took), len(crowd_programs), len(failed), ", ".join(active) or "next program")

    def run(program, extra):
        name, exe, home = program
        with lock:
            running[name] = time.monotonic()
        t = time.time()
        try:
            r = subprocess.run([exe] + extra, cwd=home, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, text=True, errors="replace",
                               env=dict(os.environ, CARGO_MANIFEST_DIR=home))
        except OSError as error:
            r = subprocess.CompletedProcess([exe], 1, str(error))
        dt = time.time() - t
        results = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", r.stdout)
        with lock:
            del running[name]
            took[name] = took.get(name, 0) + dt
            for a, b, c in results:
                count["passed"] += int(a)
                count["failed"] += int(b)
                count["ignored"] += int(c)
            # A program that died without a result has failed too.
            if r.returncode != 0 or not results or any(int(b) for _, b, _ in results):
                failed.append(name)
                print("---- FAILED %s (exit %d) ----\n%s" % (name, r.returncode, r.stdout[-20000:]), flush=True)

    apart = [a for t in TIMED for a in ("--skip", t)]
    t1 = time.time()
    used0, (busy0, taken0) = tests_used(), machine()
    queue = [q for q in crowd_programs if q[0] not in SERIAL] if crowd_too else []

    if crowd_too:
        with progress(status):
            # Consume every result so an unexpected worker exception fails
            # the command instead of silently losing the rest of its queue.
            with ThreadPoolExecutor(max_workers=jobs) as pool:
                list(pool.map(lambda q: run(q, apart), queue))
            for q in crowd_programs:
                if q[0] in SERIAL:
                    run(q, [*apart, "--test-threads=1"])
    crowd = time.time() - t1
    used, (busy, taken) = tests_used() - used0, machine()
    if crowd_too:
        times.update(took)
        checkpoint()
    t2 = time.time()
    for q in programs:
        if timed_too and q[0].endswith(" budget"):
            with progress(lambda: "timing " + q[0]):
                run(q, list(TIMED))
    alone = time.time() - t2

    os.makedirs(os.path.dirname(kept), exist_ok=True)
    if crowd_too:
        save(kept, times)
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
        if left_out:
            print("test-all: %d of %d programs left out: the same to the byte as when they passed here "
                  "(GATE_ALL=1, or no --changed, runs them)" % (len(left_out), len(programs)))
    ok = not failed and count["failed"] == 0
    print("test-all: %s: %d passed, %d failed, %d ignored in %d programs%s; build %.0f s, run %.0f s, timed alone %.0f s"
          % ("PASS" if ok else "FAIL", count["passed"], count["failed"], count["ignored"],
             len(programs) - len(left_out), " (%d unchanged, left out)" % len(left_out) if left_out else "",
             built, crowd, alone))
    for name in failed:
        print("  failed: " + name)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
