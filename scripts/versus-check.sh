#!/usr/bin/env bash
# versus-check: build versus and run exactly the tests whose failure means
# versus behaved differently (docs/design/plans/world-engagement.md section 6,
# "no world change may move a versus pin"). The integrator runs it first on
# every merge. Exit status is non-zero if any test fails or fails to build;
# the last line is a one-line PASS/FAIL summary.
#
# Why each test is in (crates/sim unless named):
#   determinism, match_edits, ggrs_synctest (net), rollback (net),
#   synctest_edits (net)
#                the simulation is a pure function; rollback agrees bit for bit
#   no_floats, knobs, oven, one_aim
#                the structural rules CLAUDE.md enforces on the simulation
#   budget (sim, net, view)
#                frame budgets, the no-allocation check and the 26 KiB World cap
#   combat, feel the design decisions and the feel properties of every kit
#   aiming, midpoints, curve
#                where abilities go; the arithmetic under frames and shifts
#   impact, knockback, effects, lockout, posture, recast, stones
#                what a blow does and what the classes leave behind
#   bulwark, bulwark_clicks, reaver, reaver_clicks, blood_mage, essence,
#   haemorrhage, blink, dual_mage, dual_spells, champion_rework,
#   thrown_shield, elementalist_{air,clicks,qol,v2,playtest}, beam, cataclysm
#                the six class kits, one by one
#   versus, fight_space, front, four, join, seats, arena
#                the versus modes and stages, their rules, seats and arenas
#   kinematics, presentation (view)
#                the frame behaves like a body; presentation that must be right
#
#   zz_sizes     the size of World and its parts, so growth is seen
#
# Left out on purpose: valley, creature and world-traversal tests (valley,
# atlas, species, critters, tutorial, courses, spawns...) unless they pin
# versus.
#
# VERSUS_PROFILE=dev runs in the debug profile instead of release.
set -euo pipefail
cd "$(dirname "$0")/.."

PROFILE="${VERSUS_PROFILE:-release}"
flag=()
if [ "$PROFILE" = release ]; then flag=(--release); fi

# One invocation, so the three crates build together. A name that exists in
# more than one crate (budget) runs in each of them, which is wanted.
tests=(determinism match_edits no_floats knobs oven one_aim budget
  combat feel aiming midpoints curve impact knockback effects lockout posture
  recast stones bulwark bulwark_clicks reaver reaver_clicks blood_mage essence
  haemorrhage blink dual_mage dual_spells champion_rework thrown_shield
  elementalist_air elementalist_clicks elementalist_qol elementalist_v2
  elementalist_playtest beam cataclysm versus fight_space front four join
  seats arena
  ggrs_synctest rollback synctest_edits
  kinematics presentation zz_sizes)

args=(-p sim -p net -p view)
for t in "${tests[@]}"; do args+=(--test "$t"); done

start=$SECONDS
if cargo test "${flag[@]}" "${args[@]}"; then
  echo "versus-check: PASS (${#tests[@]} test names, $((SECONDS - start))s, ${PROFILE})"
else
  echo "versus-check: FAIL (${#tests[@]} test names, $((SECONDS - start))s, ${PROFILE})"
  exit 1
fi
