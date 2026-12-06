---
status: draft, designer 2 of the Underfall trio
---

# The trio at 6:00: how Motes, Lakestilts and the Fernstalker interact

Pages: [motes](trio-2-motes.md), [lakestilts](trio-2-lakestilts.md), [fernstalker](trio-2-fernstalker.md).

**The design idea.** A player who stands at the lake's edge at 6:00 should be able to read the hunt as it happens, and use what they read at 8:00. Each species gives away one phase: the lights say *where*, the heads say *when*, the hunter's body says *how*.

## Beat by beat (about 90 seconds)

| Time in the scene | What happens | Who is telling the player |
| --- | --- | --- |
| 0:00 | The herd is drinking under a gold cloud: heads down in turn, a low ground note. The sentinel on the shore nods every nine seconds. The player, still, has motes on the shoulders. | Lakestilts (calm), Motes (gold = shade) |
| 0:15 | A few lights in the ferns up the shore go out, one after another, in a line moving toward the herd: a cone, 12 m wide. The player's own motes dim and slip off as it crosses behind them. | Motes (the **where**) |
| 0:25 | The sentinel's head goes up, and **all heads come up together**. The double note. The herd tightens, young inside. One young is left at the rim, its mother a step away. | Lakestilts (the **that**; the heads face the hunter) |
| 0:30 | The mantle shivers in the fern edge, 30 m off. The hunter moves only when the sentinel looks away and freezes when watched. Three stalls and three steps. | Fernstalker (the **how**: it is held by the gaze) |
| 0:55 | The sentinel's head dips to drink. | Lakestilts (the **when**, the nod) |
| 0:56 | The hunter is already low and wide; the fronds stand; the head drops to the side (the telegraph, 0.7 s). It crosses 20 m in 1.2 s and hooks the young by the neck from the side. It hauls it into the ferns. | Fernstalker (the take, its whole attack) |
| 1:00 | The nearest adults jab and stamp at where it was; the trumpet; the herd runs, the ripples going out two seconds before. The cloud over them is thrown into spray. | Lakestilts (defence, stampede) |
| 1:10 | The stampede lane goes by the player. The player is standing out of the lane's edges, or is knocked. | Lakestilts (the lane, shown by the ripples) |
| 1:30 | One adult stays at the spot, bobbing: mourning. The dark patch is still, 30 m up the fern line: the hunter, fed, hissing. The cloud over the lake comes back gold, but a dark hole remains in the ferns. | Motes, Lakestilts, Fernstalker |

## What the player has learned that they can use at 8:00

1. The dark hole in the lights is the hunter, still, and the cone shows the side it came from (Motes).
2. It lunges on the nod, and from the side: keep it in front, and do not stand where the cone points (Fernstalker, Lakestilts).
3. A fed hunter is slow and its openings are long. A hunter that has just taken is the safest it will ever be.
4. The herd is a danger of its own: do not walk between the herd and a young.
5. The gaze can hold the hunter: if a player stands where the sentinel looks at them, the hunter does not commit (the secret).

## Shared state, and who owns it

| Value | Owner | Read by |
| --- | --- | --- |
| Shade level (function of the frame) | the sim's clock | Motes (brightness), Lakestilts (tight or loose), Fernstalker (wakes) |
| Hunter position and mood | Fernstalker | Motes (dark cone), Lakestilts (alert, heads) |
| Sentinel head state, nod timer | Lakestilts (the full adult) | Fernstalker (the nod gate) |
| Young taken flag, carcass position | Fernstalker / small body | Lakestilts (mourn), Motes (dark patch holds) |
| Player still timer, lit | the fighter | Motes (gather), Fernstalker (sight range) |

## Engine budget for the scene

Full creatures: Fernstalker and the sentinel adult (2 of 2). Small bodies: 11 herd, 14 motes = 25 of 32. One hunt: the Fernstalker's. Extra state: the nod timer, the take flag and the carcass: about 12 bytes. The take at 0:56 is scripted; from 8:00 on the Fernstalker is a real fight.
