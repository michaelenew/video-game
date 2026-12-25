"""Measure real people running, from the CMU motion capture library.

    python3 measure.py <folder of .bvh> [name ...]

Prints one row a step: when the foot lands, speed, step length and rate, time
on the ground, how far ahead of the hips it lands, trunk pitch and knee bend.
The data used in this project was obtained from mocap.cs.cmu.edu. The database
was created with funding from NSF EIA-0196217. Only the numbers are kept here.
"""
import glob, sys, numpy as np

INCH = 0.0564444  # one unit of these files, metres


def rot(axis, deg):
    a = np.radians(deg); c, s = np.cos(a), np.sin(a); o, l = np.zeros_like(a), np.ones_like(a)
    m = {"X": [l, o, o, o, c, -s, o, s, c], "Y": [c, o, s, o, l, o, -s, o, c], "Z": [c, -s, o, s, c, o, o, o, l]}[axis]
    return np.stack(m, -1).reshape(-1, 3, 3)


def load(path):
    names, parent, offset, chans, stack, last = [], [], [], [], [], None
    f = open(path)
    for line in f:
        w = line.split()
        if not w: continue
        if w[0] in ("ROOT", "JOINT"): names.append(w[1]); parent.append(stack[-1] if stack else -1); chans.append([]); last = len(names) - 1
        elif w[0] == "End": names.append(names[last] + "End"); parent.append(stack[-1]); chans.append([]); last = len(names) - 1
        elif w[0] == "{": stack.append(last)
        elif w[0] == "}": stack.pop()
        elif w[0] == "OFFSET": offset.append([float(x) for x in w[1:4]])
        elif w[0] == "CHANNELS": chans[last] = w[2:]
        elif w[0] == "Frame": dt = float(w[2]); break
    data = np.loadtxt(f); data = data[1:]  # The first frame is a T pose.
    n, at, R, P = len(data), 0, [], {}
    for i, name in enumerate(names):
        off = np.tile(offset[i], (n, 1)); r = np.tile(np.eye(3), (n, 1, 1))
        for c in chans[i]:
            v = data[:, at]; at += 1
            if c.endswith("position"): off[:, "XYZ".index(c[0])] = v
            else: r = r @ rot(c[0], v)
        if parent[i] < 0: R.append(r); P[name] = off
        else: R.append(R[parent[i]] @ r); P[name] = P[names[parent[i]]] + np.einsum("nij,nj->ni", R[parent[i]], off)
    return {k: v * INCH for k, v in P.items()}, dt


def ours(path):
    """The game's own, from `cargo run -p view --example runout`: metres, 60 a second."""
    names = open(path).readline().split(); d = np.loadtxt(path, skiprows=1)
    # Twice as fine, so that both are measured by the same windows.
    n = len(d); d = np.stack([np.interp(np.arange(0, n - 1, 0.5), np.arange(n), c) for c in d.T], -1)
    # Our left is the other side of our forward from theirs.
    return {k: d[:, 3 * i:3 * i + 3] * [-1, 1, 1] for i, k in enumerate(names)}, 1 / 120


def smooth(x, k):
    w = np.hanning(k + 2)[1:-1]; w /= w.sum()
    pad = np.pad(x, [(k // 2, k // 2)] + [(0, 0)] * (x.ndim - 1), mode="edge")
    return np.apply_along_axis(lambda c: np.convolve(c, w, "valid"), 0, pad)


def angle(a, b):
    return np.degrees(np.arccos(np.clip((a * b).sum(-1) / np.linalg.norm(a, axis=-1) / np.linalg.norm(b, axis=-1), -1, 1)))


def measure(path):
    P, dt = ours(path) if path.endswith(".run") else load(path)
    up = np.array([0, 1, 0.0]); hip = (P["LeftUpLeg"] + P["RightUpLeg"]) / 2
    flat = hip * [1, 0, 1]; v = smooth(np.gradient(smooth(flat, 25), dt, axis=0), 25); speed = np.linalg.norm(v, axis=1)
    # The way they go: the velocity where it means something, else the last that did.
    d = np.zeros_like(v); good = np.where(speed > 0.6)[0]
    if len(good) == 0: return None
    for i in range(len(v)): j = good[np.argmin(abs(good - i))]; d[i] = v[j] / speed[j]
    if path.endswith(".run"): d[:] = [0, 0, 1]  # Ours runs straight, and sways back as it stops.
    right = np.cross(d, up)
    out = dict(dt=dt, speed=speed, P=P, d=d, right=right, hip=hip)
    out["acc"] = smooth(np.gradient(speed, dt)[:, None], 25)[:, 0]
    trunk = P["Neck"] - hip
    out["trunk"] = np.degrees(np.arctan2((trunk * d).sum(1), trunk[:, 1]))
    head = P["Head"] - P["Neck"]
    out["head"] = np.degrees(np.arctan2((head * d).sum(1), head[:, 1]))
    pel = P["LeftUpLeg"] - P["RightUpLeg"]; sho = P["LeftArm"] - P["RightArm"]
    out["pelvis_turn"] = np.degrees(np.arctan2(-(pel * d).sum(1), -(pel * right).sum(1)))
    out["shoulder_turn"] = np.degrees(np.arctan2(-(sho * d).sum(1), -(sho * right).sum(1)))
    floor = min(np.percentile(P[s + "ToeBase"][:, 1], 2) for s in ("Left", "Right"))
    ankle0 = min(np.percentile(P[s + "Foot"][:, 1], 2) for s in ("Left", "Right"))
    leg = np.linalg.norm(P["LeftLeg"] - P["LeftUpLeg"], axis=1).mean() + np.linalg.norm(P["LeftFoot"] - P["LeftLeg"], axis=1).mean()
    out["leg"] = leg; out["hipy"] = hip[:, 1] - floor
    steps = []
    for s in ("Left", "Right"):
        u, k, a, t = (P[s + x] for x in ("UpLeg", "Leg", "Foot", "ToeBase"))
        th = k - u; sh = a - k
        out[s + "hip"] = np.degrees(np.arctan2((th * d).sum(1), -th[:, 1]))
        out[s + "knee"] = angle(th, sh)
        out[s + "sole"] = np.degrees(np.arctan2((t - a)[:, 1], ((t - a) * d).sum(1)))
        arm, fore, hand = (P[s + x] for x in ("Arm", "ForeArm", "Hand"))
        ua = fore - arm
        out[s + "arm"] = np.degrees(np.arctan2((ua * d).sum(1), -ua[:, 1])); out[s + "elbow"] = angle(ua, hand - fore)
        out[s + "armout"] = np.degrees(np.arctan2((ua * right).sum(1) * (1 if s == "Right" else -1), np.hypot(ua[:, 1], (ua * d).sum(1))))
        out[s + "lift"] = a[:, 1] - ankle0
        slow = np.linalg.norm(smooth(np.gradient(t, dt, axis=0), 5), axis=1)
        down = (np.minimum(t[:, 1] - floor, a[:, 1] - ankle0) < 0.05) & (slow < 0.28 * np.maximum(speed, 1.2) + 0.5)
        edge = np.flatnonzero(np.diff(np.r_[0, down.astype(int), 0]))
        runs = [[b, e] for b, e in zip(edge[::2], edge[1::2])]
        joined = []
        for r in runs:
            if joined and r[0] - joined[-1][1] < 0.05 / dt: joined[-1][1] = r[1]
            else: joined.append(r)
        out[s + "down"] = [r for r in joined if (r[1] - r[0]) * dt > 0.04]
        for b, e in out[s + "down"]:
            e1 = min(e, len(a) - 1); mid = slice(b, e1 + 1)
            steps.append(dict(foot=s[0], b=b, e=e1, on=(e - b) * dt, at=a[(b + e1) // 2], ahead=((a[b] - hip[b]) * d[b]).sum(),
                behind=((t[e1] - hip[e1]) * d[e1]).sum(), knee=out[s + "knee"][b], bend=out[s + "knee"][mid].max(), sole=out[s + "sole"][b]))
    steps.sort(key=lambda s: s["b"]); out["steps"] = steps
    return out


def rows(path):
    m = measure(path)
    if m is None: return
    print(f"\n{path.split('/')[-1]}  leg {m['leg']:.2f} m  {len(m['speed']) * m['dt']:.1f} s, top {m['speed'].max():.1f} m/s")
    print("    t  foot  speed   acc  step  rate  ground ahead behind knee  bend  sole trunk  hips")
    last = None
    for s in m["steps"]:
        b, mid = s["b"], (s["b"] + s["e"]) // 2
        step = np.nan if last is None else ((s["at"] - last["at"]) * m["d"][b]).sum(); rate = np.nan if last is None else 1 / max((b - last["b"]) * m["dt"], 1e-3)
        print(f"{b * m['dt']:6.2f} {s['foot']} {m['speed'][mid]:6.1f} {m['acc'][mid]:6.1f} {step:5.2f} {rate:5.1f} {s['on']:6.2f} {s['ahead']:6.2f} {s['behind']:6.2f} {s['knee']:5.0f} {s['bend']:5.0f} {s['sole']:5.0f} {m['trunk'][mid]:5.0f} {m['hipy'][mid] / m['leg']:5.2f}")
        last = s


if __name__ == "__main__":
    for p in sorted(glob.glob(sys.argv[1] + "/**/*.[br][vu][hn]", recursive=True)):
        if len(sys.argv) < 3 or any(n in p for n in sys.argv[2:]): rows(p)
