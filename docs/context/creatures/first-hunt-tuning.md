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
