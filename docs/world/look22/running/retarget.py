"""**A person's own stride, put on our skeleton**: one whole stride of a
recording, written out as the poses crates/anim plays.

    python3 retarget.py <recordings> > crates/anim/src/clips/recorded.rs

Everything is the person's: the pelvis, the waist, the shoulders, the arms and
the way each foot swings. Three things are not. The stride is stretched to the
ground our body covers and the time a foot spends down shortened to match; a
foot that is down is held to the floor; and the two ends of the stride, which
never quite meet in a person, are eased together so that it goes round.

The data used in this project was obtained from mocap.cs.cmu.edu. The database
was created with funding from NSF EIA-0196217.
"""
import sys, numpy as np
from measure import measure

LEG, GROUND = 0.87, 0.06
# name, recording, foot, frames, our stride in metres, share of it on the ground
CLIPS = [("RUN", "016/16_46", "Right", 22, 3.90, 0.205), ("WALK", "008/08_08", "Left", 34, 1.50, 0.60)]


def frame(x, y):
    """A frame from its right and its (rough) up, a row a moment, columns the axes."""
    x = x / np.linalg.norm(x, axis=1)[:, None]; y = y - (x * y).sum(1)[:, None] * x; y /= np.linalg.norm(y, axis=1)[:, None]
    return np.stack([x, y, np.cross(x, y)], -1)


def angles(R):
    """Swing, spread and twist of `R = Rz(spread) Rx(swing) Ry(twist)`, degrees."""
    return np.degrees(np.stack([np.arcsin(np.clip(R[:, 2, 1], -1, 1)), np.arctan2(-R[:, 0, 1], R[:, 1, 1]), np.arctan2(-R[:, 2, 0], R[:, 2, 2])], -1))


def turn(a):
    s, p, t = np.radians(a).T; o, l = np.zeros_like(s), np.ones_like(s); m = lambda *v: np.stack(v, -1).reshape(-1, 3, 3); c, n = np.cos, np.sin
    return m(c(p), -n(p), o, n(p), c(p), o, o, o, l) @ m(l, o, o, o, c(s), -n(s), o, n(s), c(s)) @ m(c(t), o, n(t), o, l, o, -n(t), o, c(t))


def stride(base, name, rec, foot, n, ground, down):
    m = measure(f"{base}/{rec}.bvh"); best = None
    for a, b in zip(m[foot + "down"], m[foot + "down"][1:]):
        v = m["speed"][a[0]:b[0]]
        if b[0] - a[0] > 50 and v.min() > 1.0 and (best is None or np.ptp(v) < best[0]): best = (np.ptp(v), a, b)
    _, a, b = best; i, j = a[0], b[0]; P = m["P"]; share = (a[1] - a[0]) / (j - i)
    d = m["hip"][j] - m["hip"][i]; d[1] = 0; d /= np.linalg.norm(d); right = -np.cross([0, 1.0, 0], d); k = LEG / m["leg"]
    # When each of our frames is in the recording: a foot's time down is squeezed to ours, both halves alike.
    u = np.arange(n + 1) / n; h = u % 0.5; w = np.where(h < down % 0.5 if down < 0.5 else False, h * share / down, share + (h - down) * (0.5 - share) / (0.5 - down)) if down < 0.5 else h
    w = w + np.floor(u * 2) * 0.5; at = i + w * (j - i); floor = m["hip"][:, 1].max() - m["hipy"].max(); q = {}
    line = m["hip"][i] + w[:, None] * (m["hip"][j] - m["hip"][i])
    for name_, p in P.items():
        v = np.stack([np.interp(at, np.arange(len(p)), p[:, c]) for c in range(3)], -1) - line
        v = np.stack([v @ right, v[:, 1] + line[:, 1] - floor, v @ d], -1) * k
        q[name_] = (v - u[:, None] * (v[-1] - v[0]))[:-1]
    if foot == "Right": q = {x.replace("Left", "?").replace("Right", "Left").replace("?", "Right"): v * [-1, 1, 1] for x, v in q.items()}
    hip = (q["LeftUpLeg"] + q["RightUpLeg"]) / 2; middle = hip.mean(0) * [1, 0, 1]; q = {x: v - middle for x, v in q.items()}; hip = hip - middle; pick = lambda x: q[x]
    pelvis = frame(pick("RightUpLeg") - pick("LeftUpLeg"), pick("Spine") - pick("Hips")); side, tall = pick("RightArm") - pick("LeftArm"), pick("Neck") - hip
    # The chest stands the way the whole trunk does and turns as the shoulders do: the shoulders' own shrug would tip it.
    tall = tall / np.linalg.norm(tall, axis=1)[:, None]; chest = frame(side - (side * tall).sum(1)[:, None] * tall, tall)
    # How each stands when it stands: the recording's body has a waist of its own shape.
    P0 = m["P"]; root = angles(pelvis); root[:, 0] = root[:, 0] - root[:, 0].mean() + 3.0; top = angles(chest)
    lean = np.degrees(np.arctan2((pick("Neck") - hip)[:, 2], (pick("Neck") - hip)[:, 1])); top[:, 0] = lean + 1.0
    # Nobody runs quite straight; ours stand in for everybody, so what a person always leans or turns by is taken out.
    for a in (root, top): a[:, 1:] -= a[:, 1:].mean(0)
    root_m, chest_m = turn(root), turn(top); rel = angles(np.einsum("nji,njk->nik", root_m, chest_m))
    head = np.stack([-top[:, 0] * 0.9, -top[:, 1] * 0.6, -top[:, 2] * 0.85], -1); arms = {}
    for s, mir in (("Left", -1), ("Right", 1)):
        up = pick(s + "ForeArm") - pick(s + "Arm"); fore = pick(s + "Hand") - pick(s + "ForeArm")
        up, fore = (np.einsum("nji,nj->ni", chest_m, x / np.linalg.norm(x, axis=1)[:, None]) for x in (up, fore))
        swing = np.degrees(np.arcsin(np.clip(up[:, 2], -1, 1))); spread = np.degrees(np.arctan2(up[:, 0], -up[:, 1]))
        f = np.einsum("nji,nj->ni", turn(np.stack([-swing, spread, 0 * swing], -1)), fore)
        arms[s] = np.stack([swing, spread * mir + 7.0, np.degrees(np.arctan2(f[:, 0], f[:, 2])) * mir, np.degrees(np.arccos(np.clip(-f[:, 1], -1, 1)))], -1)
    feet = {}
    for s, start in (("Left", 0.0), ("Right", 0.5)):
        ankle, toe, knee = pick(s + "Foot"), pick(s + "ToeBase"), pick(s + "Leg"); phase = (np.arange(n) / n - start) % 1.0
        shin = np.degrees(np.arctan2((ankle - knee)[:, 2], -(ankle - knee)[:, 1])); sole = np.degrees(np.arctan2((toe - ankle)[:, 1], (toe - ankle)[:, 2]))
        flat = np.median(sole[(phase > 0.3 * down) & (phase < 0.6 * down)]); point = (shin + flat - sole + 180) % 360 - 180
        low = ankle[(phase > 0.2 * down) & (phase < 0.6 * down), 1].mean(); y = np.maximum(ankle[:, 1] - low, 0) + GROUND
        on = phase <= down + 1e-6; order = np.argsort(phase); z = ankle[:, 2].copy(); mid = ground * down / 2
        # Where it lands and leaves in the recording, and where ours must: the swing is stretched between them.
        z0, z1 = np.interp([0.0, down], phase[order], z[order]); lead = z0 / (z0 - z1)
        if name == "RUN": lead = max(lead, 0.38)  # At seven metres a second the leg behind has no more reach to give.
        n0, n1 = ground * down * lead, ground * down * (lead - 1)
        z = np.where(on, n0 - ground * phase, np.where(z < z1, n1 + (z - z1), np.where(z > z0, n0 + (z - z0), n1 + (z - z1) * (n0 - n1) / (z0 - z1)))); x = ankle[:, 0].copy(); mean = x[on].mean(); keep = np.clip(np.minimum((phase - down) / 0.12, (1 - phase) / 0.12), 0, 1); x = mean + (x - mean) * np.where(on, 0, keep)
        feet[s] = np.stack([x, y, z, point, on.astype(float)], -1)
    stand = 1.045 * LEG; low = hip[:, 1] - stand
    if name == "RUN": low = low.mean() - 0.012 + (low - low.mean()) * 1.25  # A longer stride falls further.
    hips = np.stack([hip[:, 0], low, hip[:, 2]], -1)
    rows = np.concatenate([hips, root, rel * [0.8, 1.0, 0.45], rel * [0.2, 0.0, 0.55], head, arms["Left"], arms["Right"], feet["Left"], feet["Right"]], -1)
    print(f"{name}: {rec} {m['speed'][i:j].mean():.2f} m/s, stride {np.linalg.norm(m['hip'][j]-m['hip'][i])*k:.2f} m in {(j-i)*m['dt']:.2f} s, {share:.2f} on the ground", file=sys.stderr)
    return rows


if __name__ == "__main__":
    print('''//! **Real strides, a row a frame.** GENERATED -- do not edit.
//!
//! `docs/world/look22/running/retarget.py` takes one whole stride of a person
//! out of a motion capture recording, fits it to our skeleton, the ground our
//! stride covers and the time our foot is down, and writes it here;
//! `locomotion::recorded` makes it into a clip.
//!
//! The data used in this project was obtained from mocap.cs.cmu.edu. The
//! database was created with funding from NSF EIA-0196217.
//!
//! A row, in degrees and metres in the authoring frame (left at -x, forward
//! +z): the hips' offset; the pelvis, the spine, the chest and the head as
//! swing, spread and twist; the left arm and the right as swing, spread,
//! twist and the elbow's bend; the left foot and the right as where the ankle
//! is, how far the toe points, and 1 while it is down.
''')
    for c in CLIPS:
        r = stride(sys.argv[1], *c); print(f"/// {c[1]}, from the {c[2].lower()} foot's landing.\n#[rustfmt::skip]\npub const {c[0]}: [[f32; {r.shape[1]}]; {len(r)}] = [")
        for v in r: print("    [" + ", ".join(f"{x:.3f}" if k < 3 or 23 <= k < 26 or 28 <= k < 31 else f"{x:.1f}" for k, x in enumerate(v + 0.0)) + "],")
        print("];\n")
