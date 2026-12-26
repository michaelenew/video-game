"""One stride seen from behind, in front, above and the side, people over ours,
at half speed: python3 around.py <out.mp4> <person.bvh> <ours.run>[=label] ..."""
import subprocess, sys, numpy as np
from PIL import Image, ImageDraw
from measure import measure
from film import BONES
W, H, S = 300, 330, 135


def stride(path):
    m = measure(path); best = None
    for foot, a, b in [(f, a, b) for f in ("Left", "Right") for a, b in zip(m[f + "down"], m[f + "down"][1:])]:
        v = m["speed"][a[0]:b[0]]
        if b[0] - a[0] > 50 and v.min() > 2.5 and (best is None or np.ptp(v) < best[0]): best = (np.ptp(v), a[0], b[0], foot)
    _, i, j, foot = best; P = m["P"]; d = m["hip"][j] - m["hip"][i]; d[1] = 0; d /= np.linalg.norm(d); left = np.cross([0, 1.0, 0], d); n = 34; g = np.linspace(i, j, n + 1)[:-1]
    floor = m["hip"][:, 1].max() - m["hipy"].max(); q = {}
    line = m["hip"][i] + (g - i)[:, None] / (j - i) * (m["hip"][j] - m["hip"][i])
    for k in P:
        v = np.stack([np.interp(g, np.arange(len(P[k])), P[k][:, c]) for c in range(3)], -1); q[k] = np.stack([(v - line) @ left, v[:, 1] - floor, (v - line) @ d], -1) * [1, 1, 1] * (0.86 / m["leg"])
    # Every stride drawn from a left foot's landing: a right one is mirrored.
    if foot == "Right": q = {k.replace("Left", "?").replace("Right", "Left").replace("?", "Right"): v * [-1, 1, 1] for k, v in q.items()}
    return q


VIEWS = [("from behind", lambda p: (-p[0], p[1], p[2])), ("from in front", lambda p: (p[0], p[1], -p[2])), ("from above", lambda p: (-p[0], p[2] + 0.95, -p[1])), ("from the side", lambda p: (p[2], p[1], p[0]))]


def draw(d, q, t, view, ox, oy, label):
    pts = {k: view(q[k][t]) for k in q}; at = lambda k: (ox + W / 2 + pts[k][0] * S, oy + H - 25 - pts[k][1] * S)
    for a, b in sorted(BONES, key=lambda e: -(pts[e[0]][2] + pts[e[1]][2])):
        d.line([at(a), at(b)], fill=(60, 90, 170) if "Left" in a + b else (200, 90, 40) if "Right" in a + b else (50, 50, 50), width=7)
    d.line([at("LeftArm"), at("RightArm")], fill=(50, 50, 50), width=7); d.line([at("LeftUpLeg"), at("RightUpLeg")], fill=(50, 50, 50), width=9)
    x, y = at("Head"); d.ellipse([x - 13, y - 15, x + 13, y + 11], fill=(50, 50, 50)); d.text((ox + 8, oy + 6), label, fill=(30, 30, 30))


if __name__ == "__main__":
    rows = [(p.partition("=")[0], p.partition("=")[2] or ("Person" if ".bvh" in p else "Ours")) for p in sys.argv[2:]]; q = [(stride(p), n) for p, n in rows]
    ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W * 4}x{H * len(q)}", "-r", "30", "-i", "-", "-pix_fmt", "yuv420p", "-crf", "20", sys.argv[1]], stdin=subprocess.PIPE)
    for r in range(8):
        for t in range(34):
            im = Image.new("RGB", (W * 4, H * len(q)), (240, 238, 232)); d = ImageDraw.Draw(im)
            for k, (s, n) in enumerate(q):
                for c, (name, view) in enumerate(VIEWS): draw(d, s, t, view, c * W, k * H, f"{n}, {name}")
            ff.stdin.write(im.tobytes())
    ff.stdin.close(); ff.wait()
