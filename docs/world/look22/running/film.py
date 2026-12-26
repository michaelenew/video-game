"""People above, ours below, as stick figures from the side at true speed:
python3 film.py <out.mp4> <ours.run> <recording.bvh>[:from,to] ... (needs Pillow, ffmpeg)"""
import subprocess, sys, numpy as np
from PIL import Image, ImageDraw
from measure import measure

BONES = [("Neck", "Head"), ("Hips", "Neck")] + [(s + a, s + b) for s in ("Left", "Right") for a, b in
    (("UpLeg", "Leg"), ("Leg", "Foot"), ("Foot", "ToeBase"), ("Arm", "ForeArm"), ("ForeArm", "Hand"))] + [("Neck", "LeftArm"), ("Neck", "RightArm"), ("Hips", "LeftUpLeg"), ("Hips", "RightUpLeg")]
W, H, S = 420, 300, 120


def figure(d, m, i, ox, oy, label):
    P, n = m["P"], len(m["speed"]); i = min(max(i, 0), n - 1); c, f = m["hip"][i], m["d"][i]
    floor = m["hip"][:, 1].max() - m["hipy"].max()
    at = lambda k: (ox + W * 0.45 + ((P[k][i] - c) * f).sum() * S, oy + H - 40 - (P[k][i][1] - floor) * S)
    gone = (m["hip"][i] * f).sum()
    for k in range(-6, 7):
        x = ox + W * 0.45 + (k * 0.5 - gone % 0.5) * S
        if ox < x < ox + W: d.line([x, oy + H - 38, x - 6, oy + H - 30], fill=(150, 150, 150), width=2)
    d.line([ox, oy + H - 38, ox + W, oy + H - 38], fill=(150, 150, 150), width=2)
    for a, b in sorted(BONES, key=lambda x: x[1].startswith("Left") is False):
        col = (60, 90, 170) if "Left" in a + b else (200, 90, 40) if "Right" in a + b else (50, 50, 50)
        d.line([at(a), at(b)], fill=col, width=6)
    x, y = at("Head"); d.ellipse([x - 13, y - 22, x + 13, y + 6], fill=(50, 50, 50))
    d.text((ox + 10, oy + 8), f"{label}   {m['speed'][i]:.1f} m/s", fill=(30, 30, 30))


if __name__ == "__main__":
    out, clips = sys.argv[1], []
    for a in sys.argv[2:]:
        p, _, cut = a.partition(":"); label, _, p = p.rpartition("="); m = measure(p); b, e = (float(x) for x in cut.split(",")) if cut else (0, 9)
        clips.append((m, int(b * 120), int(min(e * 120, len(m["speed"]))), label))
    cols = (len(clips) + 1) // 2; frames = max(e - b for _, b, e, _ in clips) // 4 + 12
    ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W * cols}x{H * 2}", "-r", "30", "-i", "-", "-pix_fmt", "yuv420p", "-crf", "20", out], stdin=subprocess.PIPE)
    for r in range(3):
        for t in range(frames):
            im = Image.new("RGB", (W * cols, H * 2), (240, 238, 232)); d = ImageDraw.Draw(im)
            for k, (m, b, e, label) in enumerate(clips): figure(d, m, min(b + t * 4, e - 1), (k // 2) * W, (k % 2) * H, label)
            ff.stdin.write(im.tobytes())
    ff.stdin.close(); ff.wait()
