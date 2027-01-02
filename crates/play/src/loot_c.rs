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
use sim::salvage::{Armour, Broke, Carry, Piece, Weapon};
use sim::state::World;
use sim::tuning as t;
use sim::underfall::camp;
use sim::wreck::{NoSalve, NoTake, Note, ground};

use crate::{Ev, Kind, Session, bearing_text, err, flat_gap, m};

pub(crate) use sim::wreck::{Camp, hurt_enough};

/// What the game's cover says on the road from the summit
/// (`game/src/opening.rs`), and so what an arrival says here.
pub(crate) const ARRIVED: &str = "Two days later, the relief party reaches Harrowgate.";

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

fn weapon_word(kit: Carry) -> &'static str {
    match kit.weapon() {
        Some(Weapon::Spear) => "a guard's spear",
        Some(Weapon::Maul) => "a wheelwright's maul",
        _ => "bare hands",
    }
}

fn armour_word(kit: Carry) -> &'static str {
    match kit.armour() {
        Some(Armour::Jerkin) => "a boiled jerkin",
        Some(Armour::Mail) => "a mail coat",
        _ => "no armour",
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

fn behind(off: f32) -> &'static str {
    if off.abs() > 110.0 {
        " (behind you: turn round)"
    } else {
        ""
    }
}

/// Does the piece's name hold every word?
fn named(p: Piece, args: &[&str]) -> bool {
    args.iter().all(|a| p.name().contains(&a.to_lowercase()))
}

impl Session {
    /// Whether the seat is a Recruit: the class says, not the session.
    pub(crate) fn is_recruit(&self) -> bool {
        self.w.players[0].class == sim::Class::Recruit
    }

    /// The kit the world holds for the Novice.
    fn novice_kit(&self) -> Carry {
        self.w.players[0].kit
    }

    /// The word this frame carries, if one is queued: the world decides what
    /// it does, and the tape records it.
    pub(crate) fn camp_word(&mut self) -> Travel {
        let camp = match self.camp.as_mut() {
            Some(c) => c.word(),
            None => Travel::NONE,
        };
        // A feeding queued for the morph rides a frame the kit has no word
        // for (`tend::Kept::word`).
        if camp != Travel::NONE {
            return camp;
        }
        self.morph.as_mut().map_or(Travel::NONE, |p| p.word())
    }

    /// What this frame did to the kit, read off the world before and after.
    pub(crate) fn camp_after(&mut self, before: &World, hp_before: i32, evs: &mut Vec<Ev>) {
        let at = self.ran;
        let screen = self.screen_on();
        let Some(c) = self.camp.as_mut() else {
            return;
        };
        // What is said (the dying hunter's orders, the camp's lines): told,
        // and it wakes nothing.
        if let Some(said) = c.hear(&self.w) {
            evs.push(Ev {
                kind: Kind::Says,
                at,
                text: format!("{}: \"{}\"", said.who, said.says),
            });
        }
        for n in c.after(before, &self.w, hp_before) {
            evs.push(ev(
                at,
                match n {
                    Note::Broke(b) => say(b),
                    Note::Cracked if screen => "your weapon has cracked".into(),
                    Note::Turned { .. } if screen => "your armour takes part of the blow".into(),
                    Note::Cracked => {
                        "your weapon is cracked: about 5 more blows and it is gone".into()
                    }
                    Note::Turned { back, of } => {
                        format!("your armour turns {back} of the {of} that would have landed")
                    }
                },
            ));
        }
    }

    /// `take`: the nearest piece within reach. The world does it, on the next
    /// frame, or refuses; what it would set down is said here.
    pub(crate) fn camp_take(&mut self, args: &[&str]) -> String {
        self.camp_take_at(args, false)
    }

    /// `take`, with `now`: the frame the world takes the piece on is stepped
    /// inside the command, and the reply says whether it was taken. A
    /// `take <name>` that walked to its piece uses this (`take_any`), so one
    /// `take` both walks and takes. Otherwise as [`Session::camp_take`].
    pub(crate) fn camp_take_at(&mut self, args: &[&str], now: bool) -> String {
        // The world's button takes the nearest piece only. A named one that is
        // in reach and not the nearest is stepped up to first.
        if self.camp.is_some()
            && !args.is_empty()
            && !self.nearest_is_named(args)
            && let Some(k) = self.named_in_reach(args)
            && self.is_recruit()
        {
            return self.step_and_take(k, args);
        }
        // The slot the nearest piece lies in, read before the world decides.
        let slot = self.w.piece_within_reach(0).map(|(i, _)| i);
        let Some(c) = self.camp.as_ref() else {
            return err(
                "no_loot",
                "nothing to take here",
                "`start underfall novice`",
            );
        };
        // A name the nearest does not answer to, and none in reach does: nothing
        // is taken.
        if c.take_check(&self.w).is_ok() && !self.nearest_is_named(args) {
            return err(
                "no_such_piece",
                format!("no `{}` within reach; nothing taken", args.join(" ")),
                "walk within 3 m of it, then `take <name>`",
            );
        }
        let Some(c) = self.camp.as_mut() else {
            unreachable!("there was one above");
        };
        if self.w.players[0].class != sim::Class::Recruit {
            // The kit is given on the first frame: asked for before any time has passed, it
            // was told of a death nobody had (2026-12-24).
            if self.w.frame <= 2 {
                return err(
                    "not_yet",
                    "nothing has moved since you woke",
                    "`step 1`, then `take`",
                );
            }
            return err(
                "no_kit",
                "you hold no kit since you woke, and the world takes nothing from the ground for you",
                "this is the game's rule after a death, not a reach or a distance; `gear` says what you hold",
            );
        }
        match c.take_nearest(&self.w) {
            Err(NoTake::Nothing) => err(
                "nothing_near",
                "nothing within reach",
                "walk to a `loot` line from `obs` (within 3 m) and `take`",
            ),
            Err(NoTake::Full) => err(
                "hands_full",
                format!(
                    "you carry {} pots of salve already",
                    t::salvage_salve_carry()
                ),
                "`use` one when you are hurt, then take this",
            ),
            Err(NoTake::Busy) => err("busy", "you are already taking one", "step a frame"),
            Ok((piece, set_down)) if now => match slot {
                Some(i) => self.take_stepped(i, piece, set_down),
                None => err("nothing_near", "nothing within reach", "`obs` lists `loot`"),
            },
            Ok((piece, set_down)) => {
                let mut out = format!("taking the {} on the next frame.", piece.name());
                if let Some(old) = set_down {
                    out.push_str(&format!(
                        " It SETS DOWN the {} where you stand: it will lie here, and a `take` here would pick it up again and set this one down.",
                        old.name()
                    ));
                }
                out.push_str(" `step` one frame, then `gear`.");
                out
            }
        }
    }

    /// Do the words name the piece the world's button would take now?
    fn nearest_is_named(&self, args: &[&str]) -> bool {
        self.w
            .piece_within_reach(0)
            .is_some_and(|(_, p)| named(p, args))
    }

    /// The nearest piece within the button's reach that the words name.
    pub(crate) fn named_in_reach(&self, args: &[&str]) -> Option<usize> {
        let me = self.w.players[0].pos;
        let reach = t::salvage_reach().to_f32_for_render();
        self.w
            .loose
            .iter()
            .enumerate()
            .filter_map(|(k, l)| {
                let l = (*l)?;
                let Item::Gear(p) = l.item else { return None };
                let up = l.at.y.sub(me.y).abs().raw() <= t::body_height().raw();
                let gap = flat_gap(l.at, me);
                (named(p, args) && up && gap <= reach).then_some((gap, k))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, k)| k)
    }

    /// **Walk the last steps to the piece in slot `k`**, until it is clearly
    /// the nearest and the body is still, then take it. Nothing is taken if it
    /// cannot be made the nearest, or a blow lands on the way.
    fn step_and_take(&mut self, k: usize, args: &[&str]) -> String {
        let name = args.join(" ");
        let mut all = Vec::new();
        let (mut ran, mut still, mut hit) = (0, 0, false);
        while ran < 150 && still < 10 && !hit && self.over.is_none() {
            let Some(at) = self.w.loose[k].map(|l| l.at) else {
                break;
            };
            let me = self.w.players[0].pos;
            let gap = flat_gap(at, me);
            let clear = gap < 0.3
                || self.w.loose.iter().enumerate().all(|(i, l)| {
                    i == k
                        || l.is_none_or(|l| {
                            !matches!(l.item, Item::Gear(_)) || flat_gap(l.at, me) > gap + 0.3
                        })
                });
            still = if clear { still + 1 } else { 0 };
            self.want.0 = self.look_onto(at).0;
            let bits = if clear || self.aim != self.want.0 {
                0
            } else {
                sim::Input::W
            };
            let (mut evs, n) = self.raw(bits, 1, false, None);
            ran += n;
            evs.iter_mut().for_each(|e| e.at = ran);
            hit = evs.iter().any(|e| matches!(e.kind, Kind::Hit | Kind::Dead));
            all.extend(evs);
        }
        let mut out = format!("stepping to the {name}.\n{}", self.timed(ran, &all));
        let there = self.w.piece_within_reach(0).is_some_and(|(i, _)| i == k);
        let taken = if there && !hit && self.over.is_none() {
            self.camp_take_at(args, true)
        } else {
            err(
                "not_taken",
                format!("could not get the {name} nearest; nothing taken"),
                "walk closer to it, then `take <name>`",
            )
        };
        self.settle(if hit { "hit" } else { "done" }, ran, None, None);
        out.push('\n');
        out.push_str(&taken);
        out
    }

    /// The frame a queued `take` lands on, stepped here: the world takes the
    /// piece in `slot` or leaves that slot as it was, so a change in the slot
    /// is the take. Says so, and what it set down, if anything.
    fn take_stepped(&mut self, slot: usize, piece: Piece, set_down: Option<Piece>) -> String {
        let was = self.w.loose[slot];
        let (evs, ran) = self.raw(0, 1, false, None);
        if self.w.loose[slot] == was {
            return err(
                "not_taken",
                format!("the {} was not taken", piece.name()),
                "`gear` shows what you carry; walk to the piece and `take` again",
            );
        }
        let mut out = format!("took the {}.", piece.name());
        if let Some(old) = set_down {
            out.push_str(&format!(
                " It SETS DOWN the {} where you stand: it lies here now, and a `take` here would pick it up again and set this one down.",
                old.name()
            ));
        }
        if !evs.is_empty() {
            out.push('\n');
            out.push_str(&self.timed(ran, &evs));
        }
        out
    }

    /// Whether this `take` is the leaving key: the Recruit at the captain at the
    /// top of the climb, once he has said his say (`wreck::Camp::can_leave`).
    pub(crate) fn may_leave(&self, args: &[&str]) -> bool {
        args.is_empty() && self.camp.as_ref().is_some_and(|c| c.can_leave(&self.w))
    }

    /// `take` at the captain, as the game's `X`: the Recruit goes to Harrowgate
    /// as a Recruit, loot and morph kept. Nobody is chosen at the summit.
    pub(crate) fn leave_summit(&mut self) -> String {
        if !self.camp.as_mut().is_some_and(|c| c.leave(&self.w)) {
            return err("not_taken", "nothing happened", "`take` again");
        }
        let (mut evs, ran) = self.raw(0, 1, false, None);
        if !sim::harrow::is(self.w.arena) {
            return err("not_taken", "nothing happened", "`take` again");
        }
        // Map coordinates and creature slots are local to a place.
        self.mem = Default::default();
        self.last_seen.clear();
        self.heard.clear();
        self.bot_spent.clear();
        self.bot_swim = None;
        self.bot_across = None;
        self.hunter = self.fresh_hunter();
        self.face_arrival();
        evs.push(ev(ran, ARRIVED.into()));
        self.settle("time", ran, evs.first(), None);
        self.timed(ran, &evs)
    }

    /// Whether this `take` hands over the plate: the Recruit on a camp hunter's
    /// mark with it (`World::at_camp_hunter`), naming that class or nothing.
    pub(crate) fn at_the_offer(&self, args: &[&str]) -> bool {
        self.w.at_camp_hunter(0).is_some()
            && (args.is_empty() || sim::replay::class_named(&args.join("")).is_some())
    }

    /// `take` before a camp hunter with the plate, as the game's `X`: one press
    /// is the class, the flash and the notch. The world does it.
    pub(crate) fn take_class(&mut self, args: &[&str]) -> String {
        let here = self.w.at_camp_hunter(0);
        if let Some(named) = sim::replay::class_named(&args.join(""))
            && Some(named) != here
        {
            return err(
                "not_offered",
                format!("this hunter is not the {}", named.name()),
                "walk to the hunter of the class you want and `take`",
            );
        }
        if let Err(e) = self.can_run() {
            return e;
        }
        self.ran = 0;
        let evs = self
            .frame(sim::Input::looking_at(0, self.want.0, self.want.1).travelling(Travel::TAKE));
        self.settle("time", 1, evs.first(), None);
        if evs.is_empty() {
            return err("not_taken", "nothing happened", "`take` again");
        }
        self.timed(1, &evs)
    }

    /// The people of a camp, for `obs`: at the top of the climb the captain and
    /// what `take` does at him, and the five behind him; in Harrowgate its five
    /// hunters, and what `take` does on one's mark with the plate in hand.
    pub(crate) fn camp_people(&self) -> String {
        if !self.is_recruit() {
            return String::new();
        }
        let origin = self.w.map_origin();
        let mut out = String::new();
        if sim::harrow::is(self.w.arena) {
            if self.w.standing_course().is_some() {
                return out;
            }
            for h in &sim::harrow::camp::HUNTERS {
                let cm = sim::arena::cm;
                let mut at = V3::new(cm(h.mark.x), Fx::from_int(12), cm(h.mark.z)).sub(origin);
                at.y = self.w.terrain().ground_under(at);
                out.push_str(&self.stands(&format!("The camp's {}", h.class.name()), at, 30.0));
            }
            if let Some(class) = self.w.at_camp_hunter(0) {
                out.push_str(&format!(
                    "\nYou stand before the camp's {}, the quarry plate in your hands. Use `take` to hand it over.",
                    class.name()
                ));
            }
            return out;
        }
        if !sim::underfall::is(self.w.arena) {
            return out;
        }
        let people = camp::HUNTERS
            .iter()
            .map(|h| (h.class.name(), h.mark.at))
            .chain([(camp::CAPTAIN_NAME, camp::CAPTAIN.at)]);
        for (who, mark) in people {
            out.push_str(&self.stands(who, camp::at(mark).sub(origin), 60.0));
        }
        if let Some(prompt) = self.camp.as_ref().and_then(|c| c.prompt(&self.w)) {
            out.push_str(&format!(
                "\nbefore the {}: \"{prompt}\" (here: `take`)",
                camp::CAPTAIN_NAME
            ));
        }
        out
    }

    /// Somebody standing at `at`, if they are on the screen and this near.
    fn stands(&self, who: &str, at: V3, within: f32) -> String {
        let me = self.w.players[0].pos;
        let up = at.add(V3::new(Fx::ZERO, Fx::from_int(1), Fx::ZERO));
        let gap = flat_gap(at, me);
        if me.y < at.y.sub(Fx::from_int(2)) || gap > within || !self.visible(up) {
            return String::new();
        }
        let point = at.add(self.w.map_origin());
        format!(
            "\n{who} stands d{gap:.0} {} @{:.1},{:.1}",
            bearing_text(self.off_look(at.sub(me))),
            m(point.x),
            m(point.z)
        )
    }

    /// **The Novice became a class this frame**: the session is that class's
    /// from here, with no Novice's camp.
    pub(crate) fn stepped_up(&mut self, before: &World, evs: &mut Vec<Ev>) {
        let now = self.w.players[0];
        if before.players[0].kit.is_graduated() || !now.kit.is_graduated() {
            return;
        }
        self.class = now.class;
        self.camp = None;
        self.hunter = self.fresh_hunter();
        if let Some(class) = self.w.became(0) {
            evs.push(ev(self.ran, format!("You become the {}.", class.name())));
            evs.push(ev(
                self.ran,
                format!(
                    "The {} cuts a notch in your token. “{}”",
                    class.name(),
                    sim::harrow::proof::RELEASE
                ),
            ));
        }
        evs.push(ev(
            self.ran,
            format!(
                "you are the {} now. The Novice's weapon, armour and salves stay behind. `kit` says your buttons.",
                now.class.name()
            ),
        ));
    }

    /// `use`: take a salve. The world refuses it unless one is held and the
    /// wound is worth it; the pot is spent there, on the next frame.
    pub(crate) fn camp_use(&mut self) -> String {
        let (hp, full) = (self.w.players[0].health, self.w.players[0].full_health());
        let salves = self.novice_kit().salves();
        let screen = self.screen_on();
        let Some(c) = self.camp.as_mut() else {
            return err("no_loot", "nothing to use", "`start underfall novice`");
        };
        let heals = t::salvage_salve_heals();
        match c.use_salve(&self.w) {
            Err(NoSalve::None) => err(
                "no_salve",
                "you carry no salve",
                "`gear` shows what you carry",
            ),
            Err(NoSalve::Down) => err("down", "you are down", ""),
            Err(NoSalve::Unhurt) if screen => err(
                "unhurt",
                "you are not hurt enough; it keeps",
                "use it when your bar is lower",
            ),
            Ok(_) if screen => format!(
                "you rub the salve into the wounds ({} pots left)",
                salves - 1
            ),
            Err(NoSalve::Unhurt) => err(
                "unhurt",
                format!(
                    "you are not hurt enough (hp {hp}/{full}) for a salve that mends {heals}; it keeps"
                ),
                "use it when you are missing about half of what it mends",
            ),
            Err(NoSalve::Busy) => err("busy", "you are already taking one", "step a frame"),
            Ok(to) => format!(
                "you rub the salve into the wounds: hp {hp} -> {to} on the next frame ({} pots left)",
                salves - 1
            ),
        }
    }

    /// What is held, and how much is left of it.
    pub(crate) fn camp_gear(&self) -> String {
        if self.camp.is_none() {
            return err("no_loot", "no gear", "`start underfall novice`");
        }
        let kit = self.novice_kit();
        if self.screen_on() {
            return format!(
                "gear: {}; {}; salve pots {}. Buttons: lmb, dodge, jump, crouch.",
                weapon_word(kit),
                armour_word(kit),
                kit.salves()
            );
        }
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
            "gear: {weapon}; {armour}; salve pots {}/{} (`use` mends {}). Buttons: lmb, dodge, jump, crouch.",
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
        if !sim::underfall::is(self.w.arena) {
            return String::new();
        }
        let me = self.w.players[0].pos;
        let off = self.off_look(c.wagon.sub(me));
        let d = flat_gap(c.wagon, me);
        let dir = if off.abs() > 110.0 {
            "behind you".to_string()
        } else {
            bearing_text(off)
        };
        if d > sim::tuning::salvage_heard().to_f32_for_render() {
            return String::new();
        }
        format!(
            "\nYou come to among splintered boards. Somebody in a long coat lies hurt on the ground beside you, one arm out toward a waterfall far ahead. A wheel creaks on a broken wagon {d:.0} m {dir}; what it threw lies about it -- armour, a spear, a maul, pots of salve -- where the wagon fell. Walk to a piece and `take` it; `gear` says what you hold."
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
        if !self.is_recruit() {
            // Before the first frame the kit is not on yet, which is no word
            // on what may be taken: two testers nearly did not try.
            return if self.w.frame == 0 {
                "\nheld bare hands; no armour".into()
            } else {
                "\nheld nothing: you have a class now, and the wreck's pieces are not for it".into()
            };
        }
        if self.screen_on() {
            return format!(
                "\nheld {}; {}; salves {}",
                weapon_word(kit),
                armour_word(kit),
                kit.salves()
            );
        }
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

    /// Does `obs` list the piece lying here: in sight, or so near that a
    /// `take` would close on it? It was anything within twelve metres, which
    /// told a tester of pieces behind them that had never been on the screen.
    pub(crate) fn piece_listed(&self, at: V3) -> bool {
        let me = self.w.players[0].pos;
        let gap = flat_gap(at, me);
        let up = at.add(V3::new(Fx::ZERO, Fx::ratio(1, 4), Fx::ZERO));
        let near = gap <= t::salvage_reach().to_f32_for_render()
            && (at.y.sub(me.y).abs().raw() as f32) < 6.0 * 65536.0;
        near || gap <= 70.0 && self.visible(up)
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
        out.push_str(&self.camp_people());
        if !sim::underfall::is(self.w.arena) {
            return out;
        }
        let mut unseen = false;
        let wagon_reach = Fx::from_int(50).to_f32_for_render();
        let mut seen: Vec<(f32, String)> = Vec::new();
        for (p, at) in &ground(&self.w) {
            let gap = flat_gap(*at, me);
            if !self.piece_listed(*at) {
                if flat_gap(*at, c.wagon) <= wagon_reach {
                    unseen = true;
                }
                continue;
            }
            let off = self.off_look(at.sub(me));
            let take = if gap > reach || !self.is_recruit() {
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
            let what = if gap <= 12.0 && !self.screen_on() {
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
        if unseen && gap <= t::salvage_heard().to_f32_for_render() {
            let off = self.off_look(c.wagon.sub(me));
            out.push_str(&format!(
                "\nwreck the expedition's wagon, a wheel creaking, d{gap:.0} {} @{:.1},{:.1}{}: things lie about it out of sight",
                bearing_text(off),
                m(c.wagon.x),
                m(c.wagon.z),
                behind(off),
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
        use sim::moves::champion;
        let (name, kind) = match self.novice_kit().weapon() {
            None => ("Sword (bare hands)", champion::SWORD_GROUND),
            Some(Weapon::Spear) => ("Spear", champion::SPEAR_GROUND),
            Some(Weapon::Maul) => ("Hammer", champion::HAMMER_GROUND),
        };
        let mv = sim::moves::get(sim::Class::Recruit, kind);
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
