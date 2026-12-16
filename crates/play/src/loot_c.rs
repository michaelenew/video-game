//! **Systems cut C in `play`: the Novice and the caravan's wreck**
//! (`docs/world/systems/cut-c.md`): `start underfall novice`.
//!
//! **The kit and its rules are the world's** (`sim::salvage`, `Player::kit`,
//! `World::loose`): what is carried, what lies where, the click's remap, the
//! armour's share, whether a mend or a take is allowed. This file only reads
//! them -- what `obs`, `gear` and `kit` say -- and sends the three words a
//! Novice has beside its buttons: `Novice` on the first frame (which wakes
//! the seat and lays the wreck), `Take` and `Mend`. No rule is decided here.

use sim::fixed::Fx;
use sim::input::Travel;
use sim::keep::Item;
use sim::math::V3;
use sim::salvage::{Armour, Broke, Carry, Piece, Refused, Weapon};
use sim::state::World;
use sim::tuning as t;

use crate::{Ev, Kind, Session, bearing_text, err, flat_gap, m};

/// What a Novice session of cut C holds: only the words it has yet to send,
/// and where the wagon is (for the wake's text; `sim::salvage::WAGON`).
pub(crate) struct Camp {
    /// Words queued for the next frames, oldest first: one a frame.
    words: Vec<Travel>,
    wagon: V3,
}

impl Camp {
    pub fn wake(w: &World) -> Camp {
        Camp {
            words: vec![Travel::NOVICE],
            wagon: w.wagon_at(0),
        }
    }
}

/// What lies of the wreck, and where: the world's own floor.
fn ground(w: &World) -> Vec<(Piece, V3)> {
    w.loose
        .iter()
        .flatten()
        .filter_map(|l| match l.item {
            Item::Gear(p) => Some((p, l.at)),
            _ => None,
        })
        .collect()
}

fn say(b: Broke) -> String {
    match b {
        Broke::Weapon(Weapon::Spear) => {
            "the spear's shaft splinters in your hands; you are bare-handed".into()
        }
        Broke::Weapon(Weapon::Maul) => {
            "the maul's head works loose and flies off; you are bare-handed".into()
        }
        Broke::Armour(Armour::Jerkin) => "the jerkin splits at the seams and falls off".into(),
        Broke::Armour(Armour::Mail) => "the mail coat's rings pop; you shrug it off".into(),
    }
}

fn ev(at: u32, text: String) -> Ev {
    Ev {
        kind: Kind::Loot,
        at,
        text,
    }
}

/// What a piece does, in the Oven's numbers, before it is taken.
fn does(p: Piece) -> String {
    match p {
        Piece::Weapon(Weapon::Spear) => format!(
            "lmb becomes a spear, reach 3.4 m, ~{} landed blows then it splinters",
            t::salvage_spear_blows()
        ),
        Piece::Weapon(Weapon::Maul) => format!(
            "lmb becomes a maul, heavy three-hit string, ~{} landed blows then it comes apart",
            t::salvage_maul_blows()
        ),
        Piece::Armour(Armour::Jerkin) => format!(
            "turns {}% of every hit, ~{} damage then it splits; no dodge cost",
            t::salvage_jerkin_soak(),
            t::salvage_jerkin_worth()
        ),
        Piece::Armour(Armour::Mail) => format!(
            "turns {}% of every hit, ~{} damage then it gives; the dodge is not ready for {} frames after one",
            t::salvage_mail_soak(),
            t::salvage_mail_worth(),
            t::salvage_mail_lock()
        ),
        Piece::Salve => format!(
            "`use` mends {}; only when you are missing at least {}",
            t::salvage_salve_heals(),
            t::salvage_salve_heals() / 2
        ),
    }
}

/// The most health a Novice may have and still use a salve, by the world's
/// own floor (`Carry::may_drink`).
fn hurt_enough(full: i32) -> i32 {
    let need = (t::salvage_salve_heals() as i64 * t::salvage_salve_floor() as i64 + 99) / 100;
    full - need as i32
}

fn behind(off: f32) -> &'static str {
    if off.abs() > 110.0 {
        " (behind you: turn round)"
    } else {
        ""
    }
}

impl Session {
    /// Whether this is a Novice's session.
    pub(crate) fn is_novice(&self) -> bool {
        self.camp.is_some()
    }

    /// The kit the world holds for the Novice.
    fn novice_kit(&self) -> Carry {
        self.w.players[0].kit
    }

    /// The word this frame carries, if one is queued: the world decides what
    /// it does, and the tape records it.
    pub(crate) fn camp_word(&mut self) -> Travel {
        match self.camp.as_mut() {
            Some(c) if !c.words.is_empty() => c.words.remove(0),
            _ => Travel::NONE,
        }
    }

    /// What this frame did to the kit, read off the world before and after:
    /// a blow that landed on the weapon, what broke, a hit the armour turned.
    pub(crate) fn camp_after(&mut self, before: &World, hp_before: i32, evs: &mut Vec<Ev>) {
        let at = self.ran;
        if self.camp.is_none() {
            return;
        }
        let (was, now) = (before.players[0].kit, self.w.players[0].kit);
        if was.weapon().is_some() {
            match (now.weapon(), now.left().0) {
                (None, _) => {
                    if let Some(Weapon::Spear) = was.weapon() {
                        evs.push(ev(at, say(Broke::Weapon(Weapon::Spear))));
                    } else {
                        evs.push(ev(at, say(Broke::Weapon(Weapon::Maul))));
                    }
                }
                (Some(_), Some(5)) if now.landed() != was.landed() => evs.push(ev(
                    at,
                    "your weapon is cracked: about 5 more blows and it is gone".into(),
                )),
                _ => {}
            }
        }
        // Armour: what it turned is what its count rose by, or, if it gave
        // out, what it had left.
        if let Some(a) = was.armour() {
            let turned = match now.armour() {
                Some(_) => now.turned() - was.turned(),
                None => was.left().1.unwrap_or(0),
            };
            let hp = self.w.players[0].health;
            if turned > 0 {
                evs.push(ev(
                    at,
                    format!(
                        "your armour turns {turned} of the {} that would have landed",
                        (hp_before - hp).max(0) + turned
                    ),
                ));
            }
            if now.armour().is_none() {
                evs.push(ev(at, say(Broke::Armour(a))));
            }
        }
    }

    /// `take`: the nearest piece within reach. The world does it, on the next
    /// frame, or refuses; what it would set down is said here, as it was
    /// before.
    pub(crate) fn camp_take(&mut self, args: &[&str]) -> String {
        if self.camp.is_none() {
            return err(
                "no_loot",
                "nothing to take here",
                "`start underfall novice`",
            );
        }
        let Some((_, piece)) = self.w.piece_within_reach(0) else {
            return err(
                "nothing_near",
                "nothing within reach",
                "walk to a `loot` line from `obs` (within 3 m) and `take`",
            );
        };
        // `take <name>` is the nearest only if its name holds every word.
        if !args
            .iter()
            .all(|a| piece.name().contains(&a.to_lowercase()))
        {
            return err(
                "no_such_piece",
                format!(
                    "no piece like `{}` is the nearest; the nearest is the {}",
                    args.join(" "),
                    piece.name()
                ),
                "`take` takes the nearest piece within reach; stand by the one you want",
            );
        }
        let kit = self.novice_kit();
        if let Some(Refused::Full) = kit.refusal(piece) {
            return err(
                "hands_full",
                format!(
                    "you carry {} pots of salve already",
                    t::salvage_salve_carry()
                ),
                "`use` one when you are hurt, then take this",
            );
        }
        let queued = self
            .camp
            .as_ref()
            .is_some_and(|c| c.words.contains(&Travel::TAKE));
        if queued {
            return err("busy", "you are already taking one", "step a frame");
        }
        if let Some(c) = self.camp.as_mut() {
            c.words.push(Travel::TAKE);
        }
        let mut out = format!("taking the {} on the next frame.", piece.name());
        if let Some(old) = kit.would_set_down(piece) {
            out.push_str(&format!(
                " It SETS DOWN the {} where you stand: it will lie here, and a `take` here would pick it up again and set this one down.",
                old.name()
            ));
        }
        out.push_str(" `step` one frame, then `gear`.");
        out
    }

    /// `use`: take a salve. The world refuses it unless one is held and the
    /// wound is worth it; the pot is spent there, on the next frame.
    pub(crate) fn camp_use(&mut self) -> String {
        let (hp, full) = (self.w.players[0].health, self.w.players[0].full_health());
        if self.camp.is_none() {
            return err("no_loot", "nothing to use", "`start underfall novice`");
        }
        let kit = self.novice_kit();
        if kit.salves() == 0 {
            return err(
                "no_salve",
                "you carry no salve",
                "`gear` shows what you carry",
            );
        }
        if hp <= 0 {
            return err("down", "you are down", "");
        }
        let heals = t::salvage_salve_heals();
        if !kit.may_drink(full - hp) {
            return err(
                "unhurt",
                format!(
                    "you are not hurt enough (hp {hp}/{full}) for a salve that mends {heals}; it keeps"
                ),
                "use it when you are missing about half of what it mends",
            );
        }
        let Some(c) = self.camp.as_mut() else {
            return String::new();
        };
        if c.words.contains(&Travel::MEND) {
            return err("busy", "you are already taking one", "step a frame");
        }
        c.words.push(Travel::MEND);
        let to = (hp + heals).min(full);
        format!(
            "you rub the salve into the wounds: hp {hp} -> {to} on the next frame ({} pots left)",
            kit.salves() - 1
        )
    }

    /// What is held, and how much is left of it.
    pub(crate) fn camp_gear(&self) -> String {
        if self.camp.is_none() {
            return err("no_loot", "no gear", "`start underfall novice`");
        }
        let kit = self.novice_kit();
        let (w, a) = kit.left();
        let weapon = match (kit.weapon(), w) {
            (Some(Weapon::Spear), Some(l)) => {
                format!("guard's spear on lmb (~{l} blows left; reach 3.4 m)")
            }
            (Some(Weapon::Maul), Some(l)) => {
                format!("wheelwright's maul on lmb (~{l} blows left; heavy, slow)")
            }
            _ => format!(
                "bare hands on lmb (one swing a {:.1}s)",
                t::salvage_hand_rest() as f32 / 60.0
            ),
        };
        let armour = match (kit.armour(), a) {
            (Some(Armour::Jerkin), Some(l)) => format!(
                "boiled jerkin: turns {}% of each hit (~{l} more damage)",
                t::salvage_jerkin_soak()
            ),
            (Some(Armour::Mail), Some(l)) => format!(
                "mail coat: turns {}% of each hit (~{l} more damage); the dodge is ready again only {} frames after one",
                t::salvage_mail_soak(),
                t::salvage_mail_lock()
            ),
            _ => "no armour".into(),
        };
        format!(
            "gear: {weapon}; {armour}; salve pots {}/{} (`use` mends {}). Buttons: lmb, dodge, jump, crouch; q e rmb mmb are a class's, not yours.",
            kit.salves(),
            t::salvage_salve_carry(),
            t::salvage_salve_heals()
        )
    }

    /// What the wake says: the wreck is there, and about where.
    pub(crate) fn camp_waking(&self) -> String {
        let Some(c) = self.camp.as_ref() else {
            return String::new();
        };
        let me = self.w.players[0].pos;
        let off = self.off_look(c.wagon.sub(me));
        let d = flat_gap(c.wagon, me);
        let dir = if off.abs() > 110.0 {
            "behind you".to_string()
        } else {
            bearing_text(off)
        };
        format!(
            "\nYou come to among splintered boards, the only one of the caravan who did. A wheel creaks on a broken wagon {d:.0} m {dir}; what it threw lies about it -- armour, a spear, a maul, pots of salve -- and more has rolled down the slope ahead. Walk to a piece and `take` it; `gear` says what you hold."
        )
    }

    /// The one line of `obs` that says what is held and what is left of it:
    /// blows left on the weapon, what the armour can still turn, the pots, and
    /// the health at which a salve will be taken.
    fn camp_held(&self) -> String {
        if self.camp.is_none() {
            return String::new();
        }
        let kit = self.novice_kit();
        let (w, a) = kit.left();
        let weapon = match (kit.weapon(), w) {
            (Some(k), Some(l)) => format!(
                "{} {l} blows left",
                if k == Weapon::Spear { "spear" } else { "maul" }
            ),
            _ => "bare hands".to_string(),
        };
        let armour = match (kit.armour(), a) {
            (Some(k), Some(l)) => format!(
                "{} {l} damage left to turn",
                if k == Armour::Jerkin {
                    "jerkin"
                } else {
                    "mail"
                }
            ),
            _ => "no armour".to_string(),
        };
        let (hp, full) = (self.w.players[0].health, self.w.players[0].full_health());
        let ok = hp <= hurt_enough(full) && hp < full;
        format!(
            "\nheld {weapon}; {armour}; salves {}/{}, a salve is taken at hp <= {} ({})",
            kit.salves(),
            t::salvage_salve_carry(),
            hurt_enough(full),
            if ok { "you may now" } else { "not yet" }
        )
    }

    /// `loot` and `wreck` lines for `obs`.
    pub(crate) fn camp_text(&self) -> String {
        let Some(c) = self.camp.as_ref() else {
            return String::new();
        };
        let kit = self.novice_kit();
        let me = self.w.players[0].pos;
        let reach = t::salvage_reach().to_f32_for_render();
        let mut out = String::new();
        out.push_str(&self.camp_held());
        let mut unseen = 0;
        let wagon_reach = Fx::from_int(50).to_f32_for_render();
        let mut seen: Vec<(f32, String)> = Vec::new();
        for (p, at) in &ground(&self.w) {
            let gap = flat_gap(*at, me);
            let up = at.add(V3::new(Fx::ZERO, Fx::ratio(1, 4), Fx::ZERO));
            let near = gap <= 12.0 && (at.y.sub(me.y).abs().raw() as f32) < 6.0 * 65536.0;
            if !(near || gap <= 70.0 && self.visible(up)) {
                if flat_gap(*at, c.wagon) <= wagon_reach {
                    unseen += 1;
                }
                continue;
            }
            let off = self.off_look(at.sub(me));
            let take = if gap > reach {
                String::new()
            } else {
                match kit.would_set_down(*p) {
                    Some(old) => format!(" (take: sets down your {})", old.name()),
                    None if *p == Piece::Salve && kit.salves() >= t::salvage_salve_carry() => {
                        " (your hands are full of salve)".to_string()
                    }
                    None => " (take)".to_string(),
                }
            };
            let what = if gap <= 12.0 {
                format!(": {}", does(*p))
            } else {
                String::new()
            };
            seen.push((
                gap,
                format!(
                    "\nloot {} d{gap:.0} {} @{:.1},{:.1}{take}{what}",
                    p.name(),
                    bearing_text(off),
                    m(at.x),
                    m(at.z)
                ),
            ));
        }
        // The wagon is heard and smelt before it is seen: while anything of the
        // wreck is still out of sight, it says which way, and how far.
        let gap = flat_gap(c.wagon, me);
        if unseen > 0 && gap <= t::salvage_heard().to_f32_for_render() {
            let off = self.off_look(c.wagon.sub(me));
            out.push_str(&format!(
                "\nwreck the caravan's wagon, a wheel creaking, d{gap:.0} {} @{:.1},{:.1}{}: {unseen} {} about it out of sight",
                bearing_text(off),
                m(c.wagon.x),
                m(c.wagon.z),
                behind(off),
                if unseen == 1 { "thing lies" } else { "things lie" }
            ));
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.extend(seen.into_iter().map(|s| s.1));
        out
    }

    /// `kit`, for cut C: what the buttons do now.
    pub(crate) fn camp_kit(&self) -> String {
        if self.camp.is_none() {
            return String::new();
        }
        let (name, button) = match self.novice_kit().weapon() {
            None => ("Sword (bare hands)", sim::Input::LEFT),
            Some(Weapon::Spear) => ("Spear", sim::Input::RIGHT),
            Some(Weapon::Maul) => ("Hammer", sim::Input::MIDDLE),
        };
        let kit = hunt::duel::Kit::learn(self.class);
        let mv = sim::moves::get(
            self.class,
            kit.iter()
                .find(|t| t.bits == button)
                .map(|t| t.kind)
                .unwrap_or_else(|| kit.iter().next().unwrap().kind),
        );
        format!(
            "Novice buttons: lmb {name} {}/{}/{} dmg{} reach{:.1}\n  dodge=shift jump=space crouch; nothing else is bound yet\n  {}",
            mv.startup,
            mv.active,
            mv.recovery,
            mv.damage,
            mv.reach.to_f32_for_render(),
            self.camp_gear()
        )
    }
}

impl Session {
    /// **`score`, said as a Novice's** : the replay's table names
    /// a swing by the Champion move it was -- the maul is the Champion's
    /// Hammer on the middle click, so a maul swing was credited as a hammer
    /// thrown -- and the fighter by its class. A Novice swings what it holds
    /// on the left click; the words are put right, and a note says what the
    /// numbers are of.
    pub(crate) fn novice_score(&self, text: String) -> String {
        if self.camp.is_none() {
            return text;
        }
        let mut out = String::new();
        let mut table = false;
        for line in text.lines() {
            let mut line = line.to_string();
            if line.starts_with("PLAYER 1") {
                line = line.replace("Champion", "Novice");
            }
            if line.starts_with("REPLAY") {
                line = line.replace("p1=champion", "p1=novice");
            }
            if line.contains("WHAT THEY THREW") {
                table = true;
            } else if table && line.trim_start().starts_with("dodges") {
                table = false;
            } else if table {
                for (was, now) in [
                    ("Sword", "bare-handed swing"),
                    ("Spear", "guard's spear"),
                    ("Hammer", "wheelwright's maul"),
                ] {
                    if let Some(rest) = line.trim_start().strip_prefix(was) {
                        let rest = rest.trim_start();
                        line = format!("  {now:<24} {rest}");
                        break;
                    }
                }
            }
            out.push_str(&line);
            out.push('\n');
        }
        out.push_str(
            "  (a Novice swings what it holds on the left click, so the table names what was held, not a Champion's move; armour and salves are words on the tape, so a Novice's walk replays)\n",
        );
        out
    }
}
