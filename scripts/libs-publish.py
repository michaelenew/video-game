#!/usr/bin/env python3
"""libs-publish: put the packed third-party libraries on this repository's `build-cache` release, and fetch them.

  python3 scripts/libs-publish.py publish <dir>     # upload the archives and manifests of scripts/libs-pack.sh pack
  python3 scripts/libs-publish.py fetch   <dir>     # download the ones whose key is this checkout's, into <dir>
  python3 scripts/libs-publish.py plan    <dir>     # say what publish would do, and do nothing

The release is tagged `build-cache` and is a PRE-RELEASE that is never the latest: it is not a game release, and it does not
touch the one the launcher workflow keeps (`launcher`, `.github/workflows/launcher.yml`, which creates, edits and uploads to
that tag only). Only compiled third-party libraries are in it (no crate of ours, no source, no secrets). File names carry the
key (libs-<set>-<key>.tar.zst), each with a .manifest that records the checksum. The two newest keys are kept; older ones are
deleted on publish. Only `gh api` is used. If GitHub refuses, this stops and says so.
"""
import json, os, re, subprocess, sys

TAG = "build-cache"
repo = re.sub(r"^.*github\.com[/:]", "", subprocess.check_output(["git", "remote", "get-url", "origin"], text=True).strip()).removesuffix(".git")

def gh(*args, inp=None, check=True):
    r = subprocess.run(["gh", "api", *args], input=inp, capture_output=True, text=True)
    if check and r.returncode != 0:
        sys.exit(f"libs-publish: GitHub refused: gh api {' '.join(args[:3])}: {r.stderr.strip() or r.stdout.strip()}")
    return r

def release():
    r = gh(f"repos/{repo}/releases/tags/{TAG}", check=False)
    return json.loads(r.stdout) if r.returncode == 0 else None

def keys_of(names):
    return {m.group(1) for n in names if (m := re.search(r"-([0-9a-f]{16})\.", n))}

mode, folder = sys.argv[1], sys.argv[2]
files = sorted(f for f in os.listdir(folder) if f.startswith("libs-") and f.endswith((".tar.zst", ".manifest"))) if mode != "fetch" else []
if mode in ("publish", "plan"):
    total = sum(os.path.getsize(os.path.join(folder, f)) for f in files)
    for f in files:
        print(f"  {os.path.getsize(os.path.join(folder, f)):>12,}  {f}")
    print(f"  {total:>12,}  in {len(files)} files; the biggest is {max(os.path.getsize(os.path.join(folder, f)) for f in files):,} bytes (GitHub's limit is 2 GiB)")
    if mode == "plan":
        sys.exit(0)
    rel = release()
    if rel is None:
        rel = json.loads(gh(f"repos/{repo}/releases", "-f", f"tag_name={TAG}", "-f", "name=Build cache: compiled third-party libraries",
                            "-f", "body=Compiled third-party libraries for a cold build (scripts/libs-pack.sh, scripts/libs-publish.py). Not a game release.",
                            "-F", "prerelease=true", "-F", "make_latest=false", "-F", "draft=false").stdout)
    have = {a["name"] for a in rel["assets"]}
    for f in files:
        if f in have:
            continue
        path = os.path.join(folder, f)
        ctype = "application/zstd" if f.endswith(".zst") else "text/plain"
        gh("--method", "POST", f"https://uploads.github.com/repos/{repo}/releases/{rel['id']}/assets?name={f}", "-H", f"Content-Type: {ctype}", "--input", path)
        print("uploaded", f)
    rel = release()
    newest = []
    for a in sorted(rel["assets"], key=lambda a: a["created_at"], reverse=True):
        for k in keys_of([a["name"]]):
            if k not in newest:
                newest.append(k)
    # two newest keys PER SET would be exact; keys differ per set, so keep the newest two of each set
    bysets = {}
    for a in rel["assets"]:
        m = re.match(r"libs-(.+)-([0-9a-f]{16})\.", a["name"])
        if m:
            bysets.setdefault(m.group(1), {}).setdefault(m.group(2), []).append(a)
    for s, keys in bysets.items():
        order = sorted(keys, key=lambda k: max(a["created_at"] for a in keys[k]), reverse=True)
        for k in order[2:]:
            for a in keys[k]:
                gh("--method", "DELETE", f"repos/{repo}/releases/assets/{a['id']}")
                print("deleted the old", a["name"])
elif mode == "fetch":
    os.makedirs(folder, exist_ok=True)
    rel = release()
    if rel is None:
        sys.exit("libs-publish: no build-cache release: compile instead")
    out = subprocess.check_output([os.path.join(os.path.dirname(__file__), "libs-pack.sh"), "key"], text=True).split("\n")
    want = {f"libs-{l.split()[0]}-{l.split()[1]}" for l in out if l.strip()}
    for a in rel["assets"]:
        if any(a["name"].startswith(w + ".") for w in want):
            dest = os.path.join(folder, a["name"])
            r = subprocess.run(["gh", "api", "-H", "Accept: application/octet-stream", f"repos/{repo}/releases/assets/{a['id']}"], stdout=open(dest, "wb"))
            print("fetched" if r.returncode == 0 else "FAILED", a["name"])
    # A set with no archive of this key: its newest manifest only, so the miss can say which field moved.
    for a in sorted(rel["assets"], key=lambda a: a["created_at"], reverse=True):
        m = re.match(r"libs-(.+)-([0-9a-f]{16})\.manifest$", a["name"])
        if m and not any(f"libs-{m.group(1)}-" in w and w.endswith(m.group(2)) for w in want) and not any(
                f.startswith(f"libs-{m.group(1)}-") and f.endswith(".manifest") for f in os.listdir(folder)):
            subprocess.run(["gh", "api", "-H", "Accept: application/octet-stream", f"repos/{repo}/releases/assets/{a['id']}"], stdout=open(os.path.join(folder, a["name"]), "wb"))
else:
    sys.exit(__doc__)
