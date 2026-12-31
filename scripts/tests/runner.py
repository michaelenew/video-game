"""Exercise the real test runner on a tiny offline workspace. No game build."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def exercise(root, scripts):
    def write(name, data):
        p = root / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(data + "\n")

    def check(*args, expected=None, fail=False):
        result = subprocess.run(["./scripts/test-all.py", *args], cwd=root, env=env,
                                text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        if (result.returncode != 0) != fail or (expected and expected not in result.stdout):
            raise AssertionError(result.stdout)
        print(" ".join(args), result.stdout.strip().splitlines()[-1])

    env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(root / "target"))
    subprocess.run(["git", "init", "-q"], cwd=root, check=True)
    (root / "scripts").mkdir()
    for name in ("test-all.py", "cargo.sh", "seed-target.sh"):
        shutil.copy(scripts / name, root / "scripts" / name)
    write(".gitignore", "/target")
    write("Cargo.toml", '[workspace]\nresolver="2"\nmembers=["sim","net","view"]')
    for package, test in (("sim", "a_frame_of_simulation_fits_its_budget"),
                          ("net", "the_worst_rollback_fits_inside_one_frame"),
                          ("view", "a_rendered_frame_of_view_work_fits_its_budget")):
        write(package + "/Cargo.toml", f'[package]\nname="{package}"\nversion="0.1.0"\nedition="2021"')
        write(package + "/src/lib.rs", "#[test] fn unit() {}")
        write(package + "/tests/budget.rs", f"#[test] fn {test}() {{}}\n#[test] fn required() {{}}")
    write("sim/tests/lip.rs", "#[test] fn lip() {}")
    write("view/tests/swarm.rs", "#[test] fn swarm() {}")
    write("sim/examples/unused.rs", 'compile_error!("release example"); fn main() {}')
    write("sim/tests/unrelated.rs", 'compile_error!("unrelated test");')
    check("--jobs", "0", expected="--jobs must be positive", fail=True)
    check("--timed", "--not-timed", expected="requires", fail=True)
    check("--workspace", "--timed", expected="3 passed, 0 failed")
    check("--workspace", "--exclude", "view", "--timed", expected="2 passed, 0 failed")
    check("--workspace", "--only", "lip", expected="1 passed, 0 failed")
    # A build can succeed and still leave a worker unable to launch a
    # program. Only change the mode so its content digest stays identical.
    cached = root / "target/test-passed.json"
    def lip_path():
        return next(path for path in (root / "target/release").rglob("lip-*")
                    if path.is_file() and path.suffix == "" and os.access(path, os.X_OK))

    lip = lip_path()
    mode = lip.stat().st_mode
    lip.chmod(0o600)
    check("--workspace", "--only", "lip", expected="failed: sim lip", fail=True)
    if "sim lip" in json.loads(cached.read_text()):
        raise AssertionError("launch failure cached as a pass")
    lip.chmod(mode)
    check("--workspace", "--only", "lip", "--changed", expected="1 passed, 0 failed")
    check("--workspace", "--only", "missing", fail=True)
    check("--workspace", "--tests", "--not-timed", expected="unrelated test", fail=True)
    write("sim/tests/unrelated.rs", "#[test] fn check() {}")
    check("--workspace", "--tests", "--not-timed", expected="9 passed, 0 failed")
    check("--workspace", "--tests", "--not-timed", "--changed", expected="2 passed, 0 failed")
    check("--workspace", "--not-timed", expected="release example", fail=True)
    write("sim/examples/unused.rs", "fn main() {}")
    check("--workspace", expected="12 passed, 0 failed")
    write("view/tests/swarm.rs", "#[test] fn swarm() { panic!() }")
    check("--workspace", "--tests", "--changed", "--not-timed", expected="failed: view swarm", fail=True)

if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        exercise(Path(directory), Path.cwd() / "scripts")
