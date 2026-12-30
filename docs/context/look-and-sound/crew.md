# Crew at the mast

[Opening fight and control recordings](../first-hour/intro-scene.md) · [Opening principles](../principles.md#opening-fight)

On the upper bowl ride, keep the Recruit identifiable through the first pull,
the changing direction and the fall. The pale running ends on the stern side
of the mast go to the Recruit. The other ties are older, darker hemp. A pull
at the harpoon lines straightens the waist ropes, draws the crew back and
makes them bend their knees. An actual breach adds a staggered flinch.
Keep active combat poses intact, including Dace's Bear. A loose Recruit
moving rapidly backwards over the stern reaches after the rail and kicks
one leg out. The simulation owns the flight and landing. The animation reads
position and velocity relative to the cart and the time airborne.

[The pose layer](../../../crates/game/src/cart/crew.rs) anticipates the recorded
cut inputs. The near hand can reach the drum. The other is lashed behind
the mast and checks the stroke high on the rail side. Both axes follow the
drawn palms. Plant the axe hands relative to the rendered deck when they
turn to strike. The simulation raises feet by a slope and the rendering
rotates the whole deck. Using the first for the hands and the second for the
drum can leave the blade beside the line even on a gentle bank.

Only the iron's actual state can release a cable. In [the cart renderer](../../../crates/game/src/cart.rs),
look for the short end springing clear of the drum, then the longer run falling
away from its guide. The loaded line has to remain visible as it draws the
cart over the break.

## Checks

Run the game binary tests matching `cart::crew::tests` for grip, reach and
rope tension. Check the rendered ride at normal speed with dialogue hidden.
Compare both takes from [one missing command](../first-hour/intro-scene.md#one-missing-command).
Follow the same person from the stern rail to the landing in the loose take.
Check that the crew react to the pull and that the raised axe, struck line,
miss and remaining tow can be distinguished without explanation. Test an
intact roof as a control for the flinch. Joint checks alone cannot establish
the reading of the shot.
