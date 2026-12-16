# Bytes plan: the Novice's kit in `World` (not built)

Worker D, 2026-12-16, for the Systems lead. **Nothing here is built and no `World` field was added.** What is built (`Travel::MEND`, `Travel::worn`) is a trial: words the sim cannot refuse, so a rollback or a second machine has no record of what is carried. This is what putting it in the snapshot costs, measured against `cargo test --release -p sim --test world_bytes -- --nocapture`: **26,394 B of fields, `World` 26,400 B, cap 26,624, 224 B spare** (before and after the trial words: identical).

## 1. The kit, per player (x `MAX_PLAYERS` = 8)

| Field | Type | Bytes | Why it must be there |
| --- | --- | --- | --- |
| weapon (none/spear/maul), armour (none/jerkin/mail), salves held (0-6), "dodge was held last frame" | one packed `u8` (2+2+3+1 bits) | 1 | the sim refuses a Mend with no salve, a Worn with no armour, and remaps the click only for a weapon held |
| blows the weapon has landed | `u8` (knob cap 300 lowered to 255) | 1 | wear is counted from the frame's own hits, by the sim |
| damage the armour has turned | `u16` (worth knob max 5000) | 2 | the armour gives out inside the sim, so it stops turning on every machine on the same frame |
| bare-hand rest | `u8` (cap 255) | 1 | the slow swing is a mask on the click made in the sim |
| mail's dodge lock | `u8` (cap 255) | 1 | likewise for the dodge |
| **per player** | | **6** | **x 8 seats = 48 B worst case** |

`Player` has padding already (cut-c measured one added `u8` costing 0 B: 26,400 both ways), so the true cost is between 0 and 48 B; 48 is the number to plan with. **Refusal only** (Mend/armour checked, weapon and rest left as input masks in the game, which a tape still replays): kit byte + `turned` = 3 B x 8 = **24 B**.

## 2. The wreck's pieces lying in the world

`keep::Loose` is `[Option<Lying>; 5]`, 16 B a slot (80 B), in the place's coordinates, with `Item` currently `Egg`/`Trophy`. Pieces fit as three more `Item` variants (`Weapon(kind)`, `Armour(kind)`, `Salve`), which keeps `Lying` at 16 B. Five slots do not hold the Underfall's wreck: **eight pieces** (jerkin, spear, maul, mail, four salves; one is always carried or lying, so eight never overflows, a swap sets one down as it takes one). Eight slots = **+3 x 16 = 48 B**; ten (room for an egg or two) = +80 B.

## 3. The total

| | added | `World` | spare of 26,624 |
| --- | --- | --- | --- |
| today | 0 | 26,400 | 224 |
| refusal only + 8 slots | 24 + 48 = 72 | 26,472 | 152 |
| full kit + 8 slots | 48 + 48 = 96 | **26,496** | **128** |
| full kit + 10 slots | 48 + 80 = 128 | 26,528 | 96 |

**It fits**, if nothing else takes the 224 B first. The morph and every other system will ask for the same bytes; the kit takes 43-57 % of what is left.

## 4. If it does not fit: the effects table

`World::effects` is `[Option<Effect>; 128]` = 11,264 B, **88 B a slot**; the measured peak across every class and creature is **44 of 128** (`crates/hunt/tests/effects_headroom.rs`, run with `-- --ignored --nocapture`; re-run it after any cut). `MAX_EFFECTS = 32 * POOLED_FOR`; `POOLED_FOR` also sizes debris, gusts and bolts, so cut the effects' own factor, not `POOLED_FOR`. The overdraw mask `Drank` stays 128 bits whatever the table.

| `MAX_EFFECTS` | bytes | freed | `World` | spare |
| --- | --- | --- | --- | --- |
| 128 (today) | 11,264 | 0 | 26,400 | 224 |
| 96 | 8,448 | 2,816 | 23,584 | 3,040 |
| 64 | 5,632 | 5,632 | 20,768 | 5,856 |

At 64 the peak (44) leaves 20 slots; at 96, 52. A full table already evicts the owner's own oldest, so the failure is a cast that loses its oldest effect, not a crash; 96 is the safe cut, 64 wants a peak measured with the new creatures.

## 5. How `MEND` and armour are then checked

- **`Take` replaces `Worn` and the carried-state words.** A seat sends one word, "take the piece nearest me". The sim looks in `Loose` for a piece within `Salvage: reach` of that seat's feet, moves it into the kit (a full slot sets the old piece down in a free `Loose` slot, where the seat stands), or refuses (nothing near, salves at the carry cap).
- **`Mend` is refused unless `salves > 0` and the seat is missing at least half of what a salve mends**; the sim spends the pot (`salves -= 1`) and mends. A forged word changes nothing; today's trial `MEND` mends from nothing.
- **Armour is not on the wire at all.** The sim reads the kit's armour kind and turns the Oven's share in `Player::wound` (the funnel `dual::through_the_ward` already uses; the 25 call sites reach it), adds the turned damage to `turned`, and removes the armour when it is spent. That replaces the trial's copy-run-twice `World::step_worn`, whose cost is paid every frame a Novice wears armour.
- **Weapon and hands**: the click remap, rest and mail lock move from `salvage::Carry::press` into the sim's own press of the seat; wear counts landed blows from the hit the sim already resolves (the replay table's "landed" undercount goes away).
- Rollback and a second machine then agree on everything carried: it is in the snapshot, and the tape's words are only `Take`, `Mend` and the buttons.
