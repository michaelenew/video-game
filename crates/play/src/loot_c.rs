//! **Systems cut C in `play`: the Novice and the caravan's wreck**
//! (`docs/world/systems/cut-c.md`): `start underfall novice`.
//!
//! The kit and its rules are `sim::salvage`; this is the part that is the
//! player's own game's -- what lies where, what is carried, `take`, `gear`,
//! `use` -- the way `game::bag` is outside the world. The salve is the one
//! thing here that reaches the world, and it does so as an input word
//! (`Travel::MEND`), which the tape records.

use sim::fixed::Fx;
use sim::input::Travel;
use sim::math::V3;
use sim::salvage::{Armour, Broke, Carry, Piece, Refused, Weapon};
use sim::state::{Action, World};
use sim::tuning as t;

use crate::{Ev, Kind, Session, bearing_text, err, flat_gap, m};

/// The wreck, in the Underfall's own coordinates. The caravan's wagon went
/// over the edge of the road onto the Lip behind where the Novice wakes
/// (what lies about it), and the cart behind it broke on the way down the
/// ledges and the plain: salve pots rolled from it, so a Novice who is hurt
/// below has one within a walk. Each place was walked to (`do goto`).
const WRECK: [(Piece, i32, i32); 8] = [
    (Piece::Armour(Armour::Jerkin), -14, 8),
    (Piece::Salve, -16, 12),
    (Piece::Weapon(Weapon::Spear), -2, -6),
    (Piece::Weapon(Weapon::Maul), 14, -14),
    (Piece::Armour(Armour::Mail), 30, -26),
    // Down the ledge, where the road came off the Lip.
    (Piece::Salve, -6, 57),
    // On the plain, short of the herd.
    (Piece::Salve, -4, 84),
    // Out on the plain, where the herd's grazing and the creature's hunt is:
    // the last of them, the nearest to a fight.
    (Piece::Salve, -30, 104),
];

/// Where the wagon itself is: the heart of what lies about the Lip.
const WAGON: (i32, i32) = (-4, 2);

/// What a Novice session of cut C holds.
pub(crate) struct Camp {
    pub carry: Carry,
    /// What lies about, and where.
    pub ground: Vec<(Piece, V3)>,
    /// A salve taken, to be sent as a word on the next frame.
    pub mend_next: bool,
    wagon: V3,
}

impl Camp {
    pub fn wake(w: &World) -> Camp {
        let terrain = w.terrain();
        let at = |x: i32, z: i32| {
            let (x, z) = (Fx::from_int(x), Fx::from_int(z));
            // From a little above where the floor is for the Lip, and from
            // the Lip's height for what lies below it: the highest floor
            // under a point four metres above the woken Novice's feet would
            // miss the plain, so the plain is asked from its own height.
            let from = w.players[0].pos.y.add(Fx::from_int(4));
            let y = terrain.ground_under(V3::new(x, from, z));
            V3::new(x, y, z)
        };
        Camp {
            carry: Carry::default(),
            ground: WRECK.iter().map(|&(p, x, z)| (p, at(x, z))).collect(),
            mend_next: false,
            wagon: at(WAGON.0, WAGON.1),
        }
    }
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

/// The most health a Novice may have and still use a salve.
fn hurt_enough(full: i32) -> i32 {
    full - t::salvage_salve_heals() / 2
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

    /// A frame's buttons as the Novice's hands send them.
    pub(crate) fn camp_hands(&mut self, bits: u16) -> u16 {
        match self.camp.as_mut() {
            Some(c) => c.carry.press(bits),
            None => bits,
        }
    }

    /// The word this frame carries: the armour worn, and a salve taken if
    /// one is (the world turns the share of every wound and mends, and the
    /// tape records the word).
    pub(crate) fn camp_word(&mut self) -> Travel {
        match self.camp.as_mut() {
            Some(c) => {
                let mend = std::mem::take(&mut c.mend_next);
                Travel::worn(c.carry.worn(), mend)
            }
            None => Travel::NONE,
        }
    }

    /// What this frame did to the kit: a blow of the weapon that landed, a hit
    /// the armour turned (given back in part), and what broke.
    pub(crate) fn camp_after(&mut self, before: &World, hp_before: i32, evs: &mut Vec<Ev>) {
        let at = self.ran;
        let Some(c) = self.camp.as_mut() else {
            return;
        };
        // A blow landing: a creature or a small body near enough to have been
        // struck loses health on a frame the Novice's swing is out. (The blow
        // lands on the frame a swing turns from startup into active, so that
        // frame counts as well as the ones after it.)
        let was = before.players[0];
        let out = |a: Action| matches!(a, Action::Active { .. });
        let me = self.w.players[0].pos;
        if out(was.action) || out(self.w.players[0].action) {
            let near = 8.0;
            let hit_creature = before
                .monsters
                .iter()
                .zip(self.w.monsters.iter())
                .any(|(b, a)| {
                    matches!((b, a), (Some(b), Some(a))
                        if a.health < b.health && flat_gap(a.pos, me) < near + 6.0)
                });
            let hit_critter = before
                .critters
                .all
                .iter()
                .zip(self.w.critters.all.iter())
                .any(|(b, a)| a.health < b.health && flat_gap(a.pos, me) < near);
            if hit_creature || hit_critter {
                match c.carry.landed_blow() {
                    Some(b) => evs.push(ev(at, say(b))),
                    None if c.carry.left().0 == Some(5) => evs.push(ev(
                        at,
                        "your weapon is cracked: about 5 more blows and it is gone".into(),
                    )),
                    None => {}
                }
            }
        }
        let hp = self.w.players[0].health;
        if hp > 0 && hp < hp_before {
            // What got through the armour; the world turned the rest.
            let (back, broke) = c.carry.wear(hp_before - hp);
            if back > 0 {
                evs.push(ev(
                    at,
                    format!(
                        "your armour turns {back} of the {} that would have landed",
                        hp_before - hp + back
                    ),
                ));
            }
            if let Some(b) = broke {
                evs.push(ev(at, say(b)));
            }
        }
    }

    /// `take`: the nearest piece within reach. A piece for a slot that is
    /// full sets down what is in it, where you stand -- and says so.
    pub(crate) fn camp_take(&mut self, args: &[&str]) -> String {
        let me = self.w.players[0].pos;
        let reach = t::salvage_reach().to_f32_for_render();
        let Some(c) = self.camp.as_mut() else {
            return err(
                "no_loot",
                "nothing to take here",
                "`start underfall novice`",
            );
        };
        // `take <name>` picks the piece whose name holds every word given
        // ("take salve", "take mail"); bare `take` is the nearest.
        let named = |p: &Piece| args.iter().all(|a| p.name().contains(&a.to_lowercase()));
        let within: Vec<(usize, f32)> = c
            .ground
            .iter()
            .enumerate()
            .filter(|(_, (_, at))| (at.y.sub(me.y).abs().raw() as f32) < 3.0 * 65536.0)
            .map(|(i, (_, at))| (i, flat_gap(*at, me)))
            .filter(|(_, d)| *d <= reach)
            .collect();
        let near = within
            .iter()
            .copied()
            .filter(|(i, _)| named(&c.ground[*i].0))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, _)) = near else {
            if !within.is_empty() {
                let here: Vec<&str> = within.iter().map(|(i, _)| c.ground[*i].0.name()).collect();
                return err(
                    "no_such_piece",
                    format!(
                        "no piece like `{}` within reach; here: {}",
                        args.join(" "),
                        here.join(", ")
                    ),
                    "`take <name>` with part of one of those names",
                );
            }
            return err(
                "nothing_near",
                "nothing within reach",
                "walk to a `loot` line from `obs` (within 3 m) and `take`",
            );
        };
        let piece = c.ground[i].0;
        match c.carry.take(piece) {
            Err(Refused::Full) => err(
                "hands_full",
                format!(
                    "you carry {} pots of salve already",
                    t::salvage_salve_carry()
                ),
                "`use` one when you are hurt, then take this",
            ),
            Ok(set_down) => {
                let (_, at) = c.ground.remove(i);
                let mut out = format!("took the {}.", piece.name());
                if let Some(old) = set_down {
                    out.push_str(&format!(
                        " SET DOWN the {} where you stand: it lies here, and a `take` here would pick it up again and set this one down.",
                        old.name()
                    ));
                    c.ground.push((old, at));
                }
                out.push('\n');
                out.push_str(&self.camp_gear());
                out
            }
        }
    }

    /// `use`: take a salve. The pot is spent here, and the mend goes to the
    /// world as a word on the next frame.
    pub(crate) fn camp_use(&mut self) -> String {
        let (hp, full) = (self.w.players[0].health, self.w.players[0].full_health());
        let Some(c) = self.camp.as_mut() else {
            return err("no_loot", "nothing to use", "`start underfall novice`");
        };
        if c.carry.salves == 0 {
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
        if hp > hurt_enough(full) || hp >= full {
            return err(
                "unhurt",
                format!(
                    "you are not hurt enough (hp {hp}/{full}) for a salve that mends {heals}; it keeps"
                ),
                "use it when you are missing about half of what it mends",
            );
        }
        if c.mend_next {
            return err("busy", "you are already taking one", "step a frame");
        }
        c.carry.drink();
        c.mend_next = true;
        let to = (hp + t::salvage_salve_heals()).min(full);
        format!(
            "you rub the salve into the wounds: hp {hp} -> {to} on the next frame ({} pots left)",
            c.carry.salves
        )
    }

    /// What is held, and how much is left of it.
    pub(crate) fn camp_gear(&self) -> String {
        let Some(c) = self.camp.as_ref() else {
            return err("no_loot", "no gear", "`start underfall novice`");
        };
        let (w, a) = c.carry.left();
        let weapon = match (c.carry.weapon, w) {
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
        let armour = match (c.carry.armour, a) {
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
            c.carry.salves,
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
        let Some(c) = self.camp.as_ref() else {
            return String::new();
        };
        let (w, a) = c.carry.left();
        let weapon = match (c.carry.weapon, w) {
            (Some(k), Some(l)) => format!(
                "{} {l} blows left",
                if k == Weapon::Spear { "spear" } else { "maul" }
            ),
            _ => "bare hands".to_string(),
        };
        let armour = match (c.carry.armour, a) {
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
            c.carry.salves,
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
        let me = self.w.players[0].pos;
        let reach = t::salvage_reach().to_f32_for_render();
        let mut out = String::new();
        out.push_str(&self.camp_held());
        let mut unseen = 0;
        let wagon_reach = Fx::from_int(50).to_f32_for_render();
        let mut seen: Vec<(f32, String)> = Vec::new();
        for (p, at) in &c.ground {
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
                match c.carry.would_set_down(*p) {
                    Some(old) => format!(" (take: sets down your {})", old.name()),
                    None if *p == Piece::Salve && c.carry.salves >= t::salvage_salve_carry() => {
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
        let Some(c) = self.camp.as_ref() else {
            return String::new();
        };
        let (name, button) = match c.carry.weapon {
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
