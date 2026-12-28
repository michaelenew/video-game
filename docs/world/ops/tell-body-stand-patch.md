# `tell body 33:5 --stood`: the stood body, as a patch for when first-hunt merges

`tell body <seed>` judges the generator's plain plan (`resolve`, at five metres), not the body the game stands in
the first hunt's quarry's place: that one is brought through the stand knobs (`BredStand`, `BredStandLength`,
`BredHeadCarry`, the nose and collar knobs, the front-heavy build) which exist only on the first-hunt branch. This page
is the patch that reads the stood body, made and run on scratch copies of that branch (2026-12-28). It is **not code on
the line**: `Scalar::BredStand`, `BredStandLength` and `BredHeadCarry` and `sim::breed::stand::genome_for` do not
exist there, so it cannot compile until `claude/world-first-hunt` is merged.

## Where it applies

`crates/tell/src/body.rs` (a new `tell_stood` after `tell_kind`) and `crates/tell/src/main.rs` (the `body`
subcommand, and `--carry` in `WITH_VALUE`). The knobs are set **after** `resolve`, never before: the generator's
search reads some of them, so setting them first changes which bodies it finds (the `33:5` of the plain tool would no
longer be the same animal). `BredStandLength` and `BredFrontHeavy` are baked into `stand::all()` the first time it is
asked, so they are set before the one `genome_for` call; `BredHeadCarry` is read at build time, so it can differ
between two calls in one process. When it is made real: take the five metres and the pick arithmetic from
`stand_of` in `crates/game/src/shot.rs` rather than copying them, and drop `--carry` from the commit (it is for the
before and after below).

## The patch

```diff
--- crates/tell/src/body.rs	2026-12-28 03:53:51.805586850 +0000
+++ crates/tell/src/body.rs	2026-12-28 04:05:46.107057182 +0000
@@ -985,6 +985,30 @@
     resolve(name_or_seed).map(|g| tell_body(&g))
 }
 
+/// **The body as the game stands it** (`tell body 33:5 --stood [--carry N]`),
+/// for a tree that has the stand knobs (the first hunt's branch). The plain
+/// `resolve` runs first, on the Oven as it is: the generator's search reads
+/// some of these knobs, so they are set only after it. Then the stand's pick
+/// for the seed (`BredStand`, 34 + (seed - 11) / 11 * 6 + n), its length
+/// (`BredStandLength`, five metres: the knob is non-zero, which is what stands
+/// the body the way the game does) and, when asked, the head's carry
+/// (`BredHeadCarry`, thousandths of a turn) are set, and the genome the game
+/// stands in the quarry's place (`stand::genome_for`) is measured and told.
+pub fn tell_stood(name_or_seed: &str, carry_thousandths: Option<i32>) -> Option<String> {
+    use sim::oven::{Scalar, set_scalar};
+    resolve(name_or_seed)?;
+    let s = name_or_seed.trim().trim_start_matches(['F', 'f']).replace('.', ":");
+    let (seed, n) = s.split_once(':')?;
+    let (seed, n): (i32, i32) = (seed.parse().ok()?, n.parse().ok()?);
+    set_scalar(Scalar::BredStand, 34 + (seed - 11) / 11 * 6 + n);
+    set_scalar(Scalar::BredStandLength, 5);
+    if let Some(t) = carry_thousandths {
+        set_scalar(Scalar::BredHeadCarry, t * 65536 / 1000);
+    }
+    let g = sim::breed::stand::genome_for(sim::breed::homes::FIRST_HUNT)?;
+    Some(tell_body(g))
+}
+
 #[cfg(test)]
 mod tests {
     use super::*;
--- crates/tell/src/main.rs	2026-12-28 03:53:51.805999335 +0000
+++ crates/tell/src/main.rs	2026-12-28 04:05:46.107220003 +0000
@@ -57,7 +57,8 @@
 }
 
 /// The flags every narration takes.
-const WITH_VALUE: [&str; 10] = [
+const WITH_VALUE: [&str; 11] = [
+    "--carry",
     "--kind",
     "--profile",
     "--intent",
@@ -177,6 +178,11 @@
         }
         "body" => {
             let which = *plain(rest).first().ok_or(USAGE)?;
+            if has(rest, "--stood") {
+                let carry = value(rest, "--carry").and_then(|c| c.parse().ok());
+                return tell::body::tell_stood(which, carry)
+                    .ok_or_else(|| format!("{which} is not a fresh seed (33:5) with a stand"));
+            }
             tell::body::tell_kind(which)
                 .ok_or_else(|| format!("{which} is neither a cast creature nor a seed (33:5)"))
         }
```

> **Wording update (by hand).** The verdict clauses below are graded by how far a reading is outside its range
> (`body.rs`, `GRADE_*`: a quarter of the range's width plus 5 degrees or 0.05 is "a little", three times that
> "clearly", beyond "far"). The stood-body trees quoted here are not in this branch, so the graded lines and the
> closing lines below are **edited by hand** from the old output with the rule applied, not re-run; the plain plan
> `tell body 33:5` was re-run (neck 45 degrees: "far too high"; head 0.9 m over: "clearly too high"; closing "far too
> high"). The "After" closing line, and the "Overall" line of the last table row, were not printed in the old quote
> and are given by the rule.

## Commands, and what they print

    tell body 33:5 --stood --carry 0      (the head not lowered: BredHeadCarry 0)
    tell body 33:5 --stood --carry 63     (BredHeadCarry 0.063 turns, which is what f40645c09 bakes)
    tell body 33:5 --stood                (the tuned values of the tree)

Head top over the shoulder top, and the neck angle above level, of the stood `33:5`:

| Tree | Head carry | Head top over the shoulder top | Neck angle | Narration |
| --- | --- | --- | --- | --- |
| `c6a15a3d9` (before; the knob does not exist yet) | none | 0.8 m | 45 degrees | head clearly too high, neck far too high; closing line "far too high" |
| `f40645c09` (after), `--carry 0` | 0 | 0.7 m | 45 degrees | head clearly too high, neck far too high; closing line "far too high" |
| `f40645c09` (after), `--carry 63` | 0.063 | 0.2 m | 22 degrees | head a little high, neck clearly too high (22 degrees above its range); closing line "clearly too high" |
| `f53a40f3a` (`f40645c09^`, front-heavy build 1.0), `--carry 63` | 0.063 | 0.3 m **under** | 31 degrees | neck far too high; closing line "far too high" |

The first-hunt log's expectation (0.8 m and 45 degrees before, 0.2 m and 22 degrees after) is reproduced exactly. What
is **not** met: the narration calls the after body too high for a charger as well, because `body.rs` flags a neck angle
more than 5 degrees over the kin range (a bison's, level to 10 degrees down) and a head 0.05 over its ratio range, and
22 degrees is 22 over. Whether 22 degrees and 0.2 m is a charger's carriage is the owner's judgement, not the tool's
(the owner called the after state "probably fine"); a slack in the neck-angle and head-over-shoulder rules of
`body.rs` (the `+ 5.0` and `+ 0.05` in the "too high" rule) is the change that would make the narration agree, and
it moves every cast creature's body line, so it is not made here.

### Before (`c6a15a3d9`, `tell body 33:5 --stood`)

```
A level body on four legs, 5.1 m nose to rump, tail left out. The ratios are against five real animals, with approximate figures (the table in body.rs).
Dominant animal: the charger (bison, rhinoceros, triceratops), nearest it in 4 of 8 ratios.
Departures from the charger: head over shoulder reads as the sprawler; neck angle reads as the grazer; rear leg over torso is 0.01 under its range; weight, height reads as the grazer; tail over torso reads as the stalker.
Finding: this plan needs 4 animals (charger, stalker, grazer, sprawler) for its parts. A believable creature reminds the viewer of one species; three read as a join.
Height: 3.1 m at the shoulder and 3.9 m at the top of the head: head top 0.8 m over the shoulder top. The head box itself is pitched 33 degrees above level.
Head over shoulder 1.26: nearest the sprawler (lizard, crocodile, 0.85 to 1.35), inside its range. That is 0.26 over the charger range, and the head top is 0.8 m over the shoulder top: clearly too high for a charger.
Neck angle 45 degrees above level: nearest the grazer (deer, 30 to 55 degrees up), inside its range. On a four-legged body of this stance a bison (a charger) carries it level to 10 degrees down. That is 45 degrees above the charger range: a head carried far too high for a charger.
Neck over torso 0.29: nearest the charger (bison, rhinoceros, triceratops, 0.20 to 0.45), inside its range.
Front leg over torso 0.56: nearest the charger (bison, rhinoceros, triceratops, 0.50 to 0.80), inside its range.
Rear leg over torso 0.49: nearest the charger (bison, rhinoceros, triceratops, 0.50 to 0.80), 0.01 under its range.
Weight, from the nose 0.43 of the body length: nearest the charger (bison, rhinoceros, triceratops, 0.35 to 0.48), inside its range.
Weight, height 0.79 of the shoulder height: nearest the grazer (deer, 0.70 to 0.90), inside its range.
Tail over torso 0.57: nearest the stalker (wolf, big cat, 0.50 to 1.10), inside its range.
Build, front leg: far segment 1.00 of the near (not long), thickness 0.35 of the near segment's length (a pillar).
Build, hind leg: far segment 1.00 of the near (not long), thickness 0.44 of the near segment's length (a pillar).
Shoulder over hip height 1.60: the front is high: built for a heavy head carried low, a push or a charge from the front.
The body promises charge (the shoulder stands 1.60 of the hip's height and the weight sits 0.43 of the way back from the nose, on front legs 0.35 as thick as they are long); its moves keep it: RearSlam.
The body promises bear weight (the front leg is 0.35 as thick as it is long, a pillar); its moves keep it: Stomp, RearSlam.
Overall it is nearest the charger (bison, rhinoceros, triceratops) in 4 of 8 ratios, and it would charge on a straight line with the weight forward, but it carries its head far too high for a charger (0.8 m over the shoulder top), which a charger does not do: it does not charge head low.
```

### After (`f40645c09`, `tell body 33:5 --stood`)

```
A level body on four legs, 5.4 m nose to rump, tail left out. The ratios are against five real animals, with approximate figures (the table in body.rs).
Dominant animal: the charger (bison, rhinoceros, triceratops), nearest it in 5 of 8 ratios.
Departures from the charger: head over shoulder reads as the stalker; neck angle reads as the stalker; rear leg over torso is 0.01 under its range; tail over torso reads as the stalker.
Height: 3.1 m at the shoulder and 3.3 m at the top of the head: head top 0.2 m over the shoulder top. The head box itself is pitched 11 degrees below level.
Head over shoulder 1.07: nearest the stalker (wolf, big cat, 0.90 to 1.25), inside its range. That is 0.07 over the charger range, and the head top is 0.2 m over the shoulder top: a little high for a charger.
Neck angle 22 degrees above level: nearest the stalker (wolf, big cat, level to 30 degrees up), inside its range. On a four-legged body of this stance a bison (a charger) carries it level to 10 degrees down. That is 22 degrees above the charger range: a head carried clearly too high for a charger.
Neck over torso 0.29: nearest the charger (bison, rhinoceros, triceratops, 0.20 to 0.45), inside its range.
Front leg over torso 0.56: nearest the charger (bison, rhinoceros, triceratops, 0.50 to 0.80), inside its range.
Rear leg over torso 0.49: nearest the charger (bison, rhinoceros, triceratops, 0.50 to 0.80), 0.01 under its range.
Weight, from the nose 0.43 of the body length: nearest the charger (bison, rhinoceros, triceratops, 0.35 to 0.48), inside its range.
Weight, height 0.73 of the shoulder height: nearest the charger (bison, rhinoceros, triceratops, 0.55 to 0.75), inside its range.
Tail over torso 0.57: nearest the stalker (wolf, big cat, 0.50 to 1.10), inside its range.
Build, front leg: far segment 1.00 of the near (not long), thickness 0.35 of the near segment's length (a pillar).
Build, hind leg: far segment 1.00 of the near (not long), thickness 0.44 of the near segment's length (a pillar).
Shoulder over hip height 1.60: the front is high: built for a heavy head carried low, a push or a charge from the front.
The body promises charge (the shoulder stands 1.60 of the hip's height and the weight sits 0.43 of the way back from the nose, on front legs 0.35 as thick as they are long); its moves keep it: RearSlam.
The body promises bear weight (the front leg is 0.35 as thick as it is long, a pillar); its moves keep it: Stomp, RearSlam.
Overall it is nearest the charger (bison, rhinoceros, triceratops) in 5 of 8 ratios, and it would charge on a straight line with the weight forward, but it carries its head clearly too high for a charger (0.2 m over the shoulder top), which a charger does not do: it does not charge head low.
```
