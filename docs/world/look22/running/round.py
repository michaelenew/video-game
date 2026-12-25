"""The same stride seen from behind and from above: what sways, tips, turns
and crosses. python3 round.py <recordings> <ours.run> [slowest m/s]
Every figure is for the left foot landing at 0; the right half is mirrored on."""
import glob, sys, numpy as np
from measure import measure

SHOW = [("pelvis_tip", "hip on the standing side up, degrees"), ("pelvis_turn", "left hip ahead, degrees"), ("shoulder_tip", "left shoulder up, degrees"),
    ("shoulder_turn", "left shoulder ahead, degrees"), ("trunk_side", "trunk leaning left, degrees"), ("hips_x", "hips left of the path, mm"), ("chest_x", "neck left of the path, mm"), ("head_x", "head left of the path, mm"),
    ("head_tip", "head leaning left, degrees"), ("knee_x", "left knee out from the middle, mm"), ("foot_x", "left ankle out from the middle, mm"), ("toe_out", "left toes out, degrees"),
    ("elbow_x", "left elbow out from the shoulder, mm"), ("hand_x", "left hand out from the middle, mm"), ("hand_y", "left hand over the hips, mm"), ("hand_z", "left hand ahead of the hips, mm")]


def cycles(path, least):
    m = measure(path); out = []
    if m is None: return out
    # Ours: only once the start is behind it.
    first = 1.1 if path.endswith(".run") else 0
    P = m["P"]; up = np.array([0, 1.0, 0])
    for s, o in (("Left", "Right"), ("Right", "Left")):
        for a, b in zip(m[s + "down"], m[s + "down"][1:]):
            i, j = a[0], b[0]
            if i * m["dt"] < first: continue
            sp = m["speed"][i:j]
            if j - i < 50 or sp.mean() < least or sp.max() - sp.min() > 0.25 * sp.mean(): continue
            d = m["hip"][j] - m["hip"][i]; d[1] = 0; d /= np.linalg.norm(d); left = np.cross(up, d) * (1 if s == "Left" else -1)
            g = np.linspace(i, j, 21); at = lambda k: np.stack([np.interp(g, np.arange(len(P[k])), P[k][:, c]) for c in range(3)], -1)
            q = {k: at(k.replace("L_", s).replace("R_", o)) for k in ("L_UpLeg", "R_UpLeg", "L_Leg", "L_Foot", "L_ToeBase", "Neck", "Head", "L_Arm", "R_Arm", "L_ForeArm", "L_Hand")}
            x, z, y = (lambda v: v @ left), (lambda v: v @ d), (lambda v: v[:, 1])
            hip = (q["L_UpLeg"] + q["R_UpLeg"]) / 2; line = lambda v: v - np.linspace(v[0], v[-1], 21) - (v - np.linspace(v[0], v[-1], 21))[:-1].mean()
            mid = np.linspace(x(hip)[0], x(hip)[-1], 21) + (x(hip) - np.linspace(x(hip)[0], x(hip)[-1], 21))[:-1].mean()
            deg = lambda a, b: np.degrees(np.arctan2(a, b)); pel, sho = q["L_UpLeg"] - q["R_UpLeg"], q["L_Arm"] - q["R_Arm"]; k = 0.86 / m["leg"] * 1000
            foot = q["L_ToeBase"] - q["L_Foot"]; tr = q["Neck"] - hip; hd = q["Head"] - q["Neck"]
            out.append(dict(pelvis_tip=deg(y(pel), x(pel)), pelvis_turn=deg(z(pel), x(pel)), shoulder_tip=deg(y(sho), x(sho)), shoulder_turn=deg(z(sho), x(sho)), trunk_side=deg(x(tr), y(tr)),
                hips_x=(x(hip) - mid) * k, chest_x=(x(q["Neck"]) - mid) * k, head_x=(x(q["Head"]) - mid) * k, head_tip=deg(x(hd), y(hd)), knee_x=(x(q["L_Leg"]) - mid) * k, foot_x=(x(q["L_Foot"]) - mid) * k,
                toe_out=deg(x(foot), np.maximum(z(foot), 0.03)), elbow_x=(x(q["L_ForeArm"]) - x(q["L_Arm"])) * k, hand_x=(x(q["L_Hand"]) - mid) * k, hand_y=(y(q["L_Hand"]) - y(hip)) * k, hand_z=(z(q["L_Hand"]) - z(hip)) * k, name=path.split("/")[-1]))
    return out


if __name__ == "__main__":
    least = float(sys.argv[3]) if len(sys.argv) > 3 else 3.4
    real = [c for p in sorted(glob.glob(sys.argv[1] + "/**/*.bvh", recursive=True)) for c in cycles(p, least)]; mine = cycles(sys.argv[2], 6.0)
    print(sorted({c["name"] for c in real}), len(real), "strides; ours", len(mine)); print("%-22s" % "of the stride", " ".join("%5d" % p for p in range(0, 100, 10)))
    for w, what in SHOW:
        # Whole strides of a pair of legs: people's two halves are averaged by the mirroring above.
        for n, g in (("people", real), ("ours", mine)):
            a = np.array([c[w] for c in g]); print("%-13s %-8s" % (w if n == "people" else "", n), " ".join("%5.0f" % v for v in a.mean(0)[:-1:2]), "   swing %4.0f" % (np.ptp(a[:, :-1], axis=1).mean()), what if n == "people" else "")
