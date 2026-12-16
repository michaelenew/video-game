# Bytes plan: the Novice's kit in `World` (built, worker F, 2026-12-16)

Worker D, 2026-12-16, for the Systems lead; **built by worker F the same day, the numbers it measured are in section 6.** What follows was the plan; what was a trial (`Travel::worn`, `World::step_worn`) is gone, and `Travel::MEND` is now checked. The plan began from a trial: words the sim cannot refuse, so a rollback or a second machine has no record of what is carried. This is what putting it in the snapshot costs, measured against `cargo test --release -p sim --test world_bytes -- --nocapture`: **26,394 B of fields, `World` 26,400 B, cap 26,624, 224 B spare** (before and after the trial words: identical).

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

## 6. As built (worker F): the measured numbers and what differs from the plan

**Commit 1, the effects table 128 to 96** (`MAX_EFFECTS = 24 * POOLED_FOR`). Peak measured by `effects_headroom` after the cut: **44 of 96**, margin 52 (eight Blood mage seats against the Mantis), the same peak as before. `World` **26,400 to 23,200 B** (sum of fields 26,394 to 23,194): 3,200 B freed, not the 2,816 estimated, because an `Option<Effect>` slot is 100 B, not 88. `four.rs` pinned `MAX_EFFECTS >= 128` and now pins `>= 96`.

**Commit 2, the kit** (`sim::salvage::Carry` in `Player::kit`; `keep::LOOSE` 5 to 8): `World` **23,200 to 23,264 B** (sum of fields 23,194 to 23,250), so **+64 B**, not the +96 B of the table above: `Player`'s padding absorbed part of the 48 B of kit. **Spare under the 26,624 cap: 3,360 B.**

What differs from the plan above:

- **One `Item::Gear(Piece)` variant**, not three, so every exhaustive `match` on `Item` gains one arm instead of three. `Lying` is still 16 B. A piece lying is never picked up by walking over it (`step_keep` skips it): it is taken with `Take`.
- **The weapon's two bits are four states**: no kit, bare hands, spear, maul. All-zero `Carry::NONE` is a seat that is not a Novice, which is how "a seat with no kit does exactly what it does today" costs nothing: `press`, `wound` and `hash_player` all skip it, and the checksum of a seat with no kit is what it was (the 51 versus pins hold). The wire has **one more word, `Novice`**, sent on a Novice's first frame, which sets the kit and lays the wreck (in the Underfall only, as many pieces as there is floor for), so a tape that begins from the ordinary `Start` replays a Novice's whole walk bit for bit.
- **The words** share one byte, the mend byte, and are told apart by the high byte: `0` Mend, `1` Take, `2` Novice. The worn byte is gone with `Travel::worn`, `Destination::Worn` and `World::step_worn`. **A 23rd creature species collides with `MEND_BYTE`**: the credits' range is `CREDIT..MEND_BYTE` (22 species at most, 17 today), asserted at compile time in `input.rs`; a 23rd needs the words moved to another byte first.
- **Knobs**: one added, `Salvage: a salve is taken only when missing this share of what it mends` (50 %), because the "half" was a number in `play`; four caps lowered from 300 to 255 (hand rest, spear blows, maul blows, mail lock), since each is held in a byte (the baked values, 60, 45, 26, 90, are unchanged).
- **Armour** is `Carry::turn`, called from `Player::wound` right after `dual::through_the_ward`: the Oven's share of the wound (`damage * share / 100`, rounded down), no more than the armour has left, counted in `turned`, removed when `turned` reaches its worth. `spend_health` (the Blood mage's cost, the Dual mage's meter) never goes through `wound`; the one self-inflicted wound that does is the Dual mage's own beings (`unbidden_damage`), and the Dual mage cannot wear armour.
- **Wear**: counted where the sim resolves a landed blow on a creature or a critter (`trade_with`, the critter swing). A blow on another fighter is not counted (no Novice fights one).
- **Left in the plan, not built**: the replay judge's `landed` column (`score`) still counts a Novice's spear as the judge sees it (0), not as the kit does; the sim's own count is `Carry::landed()`.

## 7. Accounted (the lead, 2026-12-16, for the engine lead)


| Commit | `effects` | `loose` | `picked` | fields | `World` |
| --- | --- | --- | --- | --- | --- |
| 13470a91 (before) | 11,264 (128 x 88) | 80 (5 x 16) | 16 | 26,394 | 26,400 |
| cut | 8,064 (96 x 84) | 80 | 16 | 23,194 | 23,200 |
| kit | 8,064 | 128 (8 x 16) | 24 | 23,250 | 23,264 |

- **The cut freed 3,200 B, not the plan's 2,816.** 32 slots x 88 B =
  2,816, and **every remaining slot shrank by 4 B** (88 -> 84): an
  effect's `drank` mask is `Bits<{ words_for(MAX_EFFECTS) }>`
  (`effects.rs`), one bit per effect slot, so 128 bits (four words) became
  96 (three). 96 x 4 = 384. The plan said `Drank` stays 128 bits; it does
  not -- it follows the table.
- **The kit cost 64 B, not the plan's 96.** `Player::kit` (6 B) went into
  `Player`'s padding: `players` is 5,760 before and after. `loose` 5 -> 8
  slots is +48; `picked` grew 2 -> 3 B a slot (`Item` gained `Gear(Piece)`),
  +8; the struct's own padding +8.
- 26,400 - 2,816 - 384 + 48 + 8 + 8 = 23,264.
