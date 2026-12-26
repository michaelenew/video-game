# Hits: which move is which kind

For the owner to correct. The letters are in `crates/look/src/hit.rs`
(`KINDS`); a change there is the whole change. All six kinds are drawn. A
Novice's bare hands are blunt; its spear is the Champion's Spear and its maul
the Hammer. The blow that kills draws its own kind larger.

| Class | cut | blunt | pierce | from below | lightning | finisher |
|---|---|---|---|---|---|---|
| Bulwark | - | Bash, Slam, Grapple, Rebound, Battering ram, Shield step | - | - | - | Unload |
| Champion | Sword, Backcut, Upcut, Whirl, Air sword, Rush slash, Rush sweep, Rising cut, Crescent | Hammer, Air hammer, Uppercut, Pole vault, Repel | Spear, Skewer, Air spear, Rush stab, Pole drive | Uproot, Earthbreaker, Shockwave | - | Thousand Cuts, Meteor, Heaven-piercer |
| Shadow Reaver | Reave, Sentence, Send shadow, Whirl, Tumble, Rising whirl | - | Fan, Shuriken | - | - | Guillotine, Plunge, Gallows |
| Elementalist | - | Gale, Landfall, Downdraft, Air ball | Bolt, Air bolt, Cinder spray | Fissure, Fire pillar, Updraft, Quake, Tremor, Fire carpet, Fire fountain, Earth jump | - | Cataclysm |
| Blood mage | Rend, Red claw, Sweep, Rising rend, Reaped thorns, Rising reap, Plant lash, Rip | Coagulate | Cast, Impaled | Black spike, Rising spike | - | Heart |
| Dual mage | Halo, Flurry dash | Descent, Yank, Sanctuary, Devour | Dark auto, Light auto, Lance | Grasping shade | Chain, Veil, Smite, Storm | Judgement, Abyss, Annihilation, Equinox |

## Open: some falls in a fighter's health show nothing

A fighter's health also falls to what he pays himself, so a fall is shown as a
blow only when somebody can be named for it (`view::hits::fighter`). Three
things that do hurt him name nobody the snapshot keeps, and show nothing:

- **A latch's bites** (gnawers): damage on a clock with no blow out and no stun.
- **Floor hazards** (acid, fire of a fight's floor): the floor laid it, and the
  snapshot does not say who.
- **A slam's landing** (spiked into the floor): paid on the landing, after the
  blow that spiked him has gone by; in a hunt it is named for the creature, in
  versus for nobody.
