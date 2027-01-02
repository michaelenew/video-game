# First hunt: the fights lead's tuning log (2027-01-02)

Back to [the first hunt](first-hunt.md). Knobs added, both **off** (0) so no
behaviour has moved yet: `FirstQuickAfter` holds the bite and back kick until
the animal has lost that share of its health; `FirstBreath` adds frames after
each close move (not the charge). Try without committing:
`bredfight --kind 65 --by normal --class champion --set FirstBreath=60,FirstQuickAfter=16384`.

Measured (8 seeds, 5 classes x beginner/normal/expert): the quick-move hold
alone changes little, the beginner still dies in about 20 s. Breath 120 cuts HP
lost (Champion normal 924 to 631, Blood 783 to 337) and wins rise, but guarded
time goes up to 72-76%, so the breath has to be a visible step away, not a pause.
The beginner pilot never leaves reach; it is a policy, not a person.

## Rule 1 built (commit after this note): the breath is a step back

`FirstBreath` = 60 frames and `FirstBreathOut` = 4 m are live. After any close
move (not the Charge or the Shake) the animal walks straight away from the
fighter, head up, until 4 m off, and only then chooses its next move
(`Brain::wish`, no new saved state: it reads the rest it already keeps).
`FirstQuickAfter` stays 0 (measured null). `bredfight` now counts "guarded"
only within 6 m of the fighter, so a step back is not a guard.
Tables (8 seeds, breath 60): beginner pilot still 0/8 for four classes (Dual 4/7)
but lives 36-58 s, not 20 s; normal wins 6/8 Champion, 8/8 the rest; expert
35-40 s Champion/Reaver/Blood, 9 s Elementalist, 15 s Dual. Guarded 55-60%.
Still short: the Elementalist wins in 9-12 s (rule 3, the opening cap); the
longest stretch with nothing to answer is 9-17 s for a fighter who is slow to
follow the step back (target 6 s): watch this when the cap is built.

