//! **TRIAL, throwaway (not for merging): the three clicks, one at a time or
//! all at once.** `start underfall novice-p` is `SalvageClicks` 1 (a click
//! added by each weapon taken), `novice-q` is 2 (all three from waking). The
//! rule is the sim's (`sim::salvage`); this is the start words, what the
//! tester is told, which click an intent uses, and the counting that goes to
//! the side log (`--lure-log`) and never into a reply.

use hunt::Hands;
use sim::fixed::Fx;
use sim::moves::champion;
use sim::oven::Scalar;
use sim::salvage::Weapon;
use sim::state::{Action, Player, World};
use sim::{Class, Input};

use crate::{Ev, Kind, Session, err};

/// A click: its button, its word, its weapon, what it is for, and its move.
struct Click {
    bit: u16,
    key: &'static str,
    said: &'static str,
    name: &'static str,
    is: &'static str,
    slot: u8,
}

const CLICKS: [Click; 3] = [
    Click {
        bit: Input::LEFT,
        key: "lmb",
        said: "left click",
        name: "sword",
        is: "wide and close",
        slot: sim::state::SLOT_POKE,
    },
    Click {
        bit: Input::RIGHT,
        key: "rmb",
        said: "right click",
        name: "spear",
        is: "long and narrow, 3.4 m",
        slot: champion::SPEAR_GROUND,
    },
    Click {
        bit: Input::MIDDLE,
        key: "mmb",
        said: "middle click",
        name: "hammer",
        is: "slow and heavy, knocks a big creature down sooner",
        slot: champion::HAMMER_GROUND,
    },
];

fn of(held: u16) -> impl Iterator<Item = &'static Click> {
    CLICKS.iter().filter(move |c| held & c.bit != 0)
}

/// The mode a start's words ask for.
pub(crate) fn word(args: &[&str]) -> i32 {
    if args.contains(&"novice-p") {
        1
    } else if args.contains(&"novice-q") {
        2
    } else {
        0
    }
}

/// The Oven's knob, written only when it differs (it is one for the whole
/// process).
pub(crate) fn set_mode(mode: i32) {
    if sim::oven::scalar(Scalar::SalvageClicks) != mode {
        sim::oven::set_scalar(Scalar::SalvageClicks, mode);
    }
}

/// `lmb`, `rmb` or `mmb`.
pub(crate) fn button(word: &str) -> Option<u16> {
    CLICKS.iter().find(|c| c.key == word).map(|c| c.bit)
}

/// How far an intent's click reaches: its own move's reach.
pub(crate) fn reach(click: u16, hands: &Hands, me: &Player) -> Fx {
    match of(click).next() {
        Some(c) => sim::state::live_reach(me, &sim::moves::get(me.class, c.slot)),
        None => hands.reach(me),
    }
}

fn which(w: Weapon) -> &'static Click {
    match w {
        Weapon::Spear => &CLICKS[1],
        Weapon::Maul => &CLICKS[2],
    }
}

/// A weapon lying: what taking it gives.
pub(crate) fn offers(w: Weapon) -> String {
    let c = which(w);
    format!(
        "`take` it and {} ({}) is yours: your {}, {}",
        c.said, c.key, c.name, c.is
    )
}

pub(crate) fn keys(held: u16) -> String {
    of(held).map(|c| c.key).collect::<Vec<_>>().join(", ")
}

/// `obs`'s held line.
pub(crate) fn held(held: u16) -> String {
    let v: Vec<String> = of(held)
        .map(|c| format!("{} ({})", c.name, c.key))
        .collect();
    v.join(", ")
}

pub(crate) fn gear(held: u16) -> String {
    let v: Vec<String> = of(held)
        .map(|c| format!("{} on {} ({})", c.name, c.key, c.is))
        .collect();
    v.join("; ")
}

/// `kit`'s lines, a click each.
pub(crate) fn moves(held: u16) -> String {
    of(held)
        .map(|c| {
            let mv = sim::moves::get(Class::Champion, c.slot);
            format!(
                "\n  {} {} {}/{}/{} dmg{} reach{:.1}",
                c.key,
                c.name,
                mv.startup,
                mv.active,
                mv.recovery,
                mv.damage,
                mv.reach.to_f32_for_render()
            )
        })
        .collect()
}

/// What each click has done this session, for the side log.
#[derive(Clone, Copy, Default)]
pub(crate) struct Tally {
    given: u16,
    swings: [u32; 3],
    hits: [u32; 3],
    told: ([u32; 3], [u32; 3]),
}

impl Session {
    /// The trial mode of this session: 0 for every other one.
    pub(crate) fn click_mode(&self) -> i32 {
        if self.is_novice() {
            sim::tuning::salvage_clicks()
        } else {
            0
        }
    }

    pub(crate) fn clicks_held(&self) -> u16 {
        self.w.players[0].kit.clicks()
    }

    /// The click an attack or approach is to use: the one named, or the only
    /// one in hand.
    pub(crate) fn click_for(
        &self,
        verb: &str,
        target: Option<&str>,
        named: Option<&str>,
    ) -> Result<u16, String> {
        if self.click_mode() == 0 {
            return Ok(0);
        }
        let have = self.clicks_held();
        if let Some((word, bit)) = named.and_then(|w| button(w).map(|b| (w, b))) {
            if have & bit == 0 {
                return Err(err(
                    "no_click",
                    format!("there is nothing on {word}"),
                    &format!("in hand: {}", gear(have)),
                ));
            }
            return Ok(bit);
        }
        if have.count_ones() == 1 {
            return Ok(have);
        }
        let target = target.unwrap_or("near");
        let first = of(have).nth(1).map_or("lmb", |c| c.key);
        Err(err(
            "which_click",
            format!("you hold more than one click: {}", gear(have)),
            &format!("add one, e.g. `do {verb} {target} {first}`"),
        ))
    }

    /// What the waking says is in hand.
    pub(crate) fn clicks_waking(&self) -> String {
        match self.click_mode() {
            1 => "\nA short sword is in your hand: left click (lmb) swings it, wide and close."
                .into(),
            2 => {
                let v: Vec<String> = CLICKS
                    .iter()
                    .map(|c| format!("your {} on {} ({}), {}", c.name, c.said, c.key, c.is))
                    .collect();
                format!("\nIn your hands: {}.", v.join("; "))
            }
            _ => String::new(),
        }
    }

    /// The news of a click just given.
    fn click_news(&self, c: &Click) -> String {
        format!(
            "{}{} ({}) is yours now: your {}, {}. `do attack near {}` swings it.",
            c.said[..1].to_uppercase(),
            &c.said[1..],
            c.key,
            c.name,
            c.is,
            c.key
        )
    }

    /// `help` in these sessions: what is in hand at waking, and the click word.
    pub(crate) fn clicks_help(&self, text: String) -> String {
        let mode = self.click_mode();
        if mode == 0 {
            return text;
        }
        let (hand, more) = if mode == 1 {
            ("sword on lmb", "")
        } else {
            (
                "sword on lmb, spear on rmb, hammer on mmb",
                " (or `rmb`, `mmb`)",
            )
        };
        let text = text.replace(
            "start underfall novice: a Novice (lmb, dodge, jump)",
            &format!("you are a Novice ({hand}, dodge, jump)"),
        );
        format!(
            "{text}\nCLICK   `do attack`, `do approach` and `fight` take the click to use as a word: `do attack near lmb`{more}."
        )
    }

    /// Read off the world what the frame just run did with each click.
    pub(crate) fn count_clicks(&mut self, before: &World, evs: &mut Vec<Ev>) {
        if self.click_mode() == 0 {
            return;
        }
        let (was, now) = (before.players[0], self.w.players[0]);
        if !now.kit.is_novice() {
            return;
        }
        let t = self.w.frame;
        let held = now.kit.clicks();
        let new = held & !self.tally.given;
        self.tally.given |= held;
        for c in of(new) {
            self.side
                .push(format!("f{t} lure reached: click {} given t={t}", c.name));
        }
        // A click added during play is news; the ones woken with are said by
        // the waking.
        if was.kit.is_novice() {
            for c in of(held & !was.kit.clicks()) {
                let text = self.click_news(c);
                evs.push(Ev {
                    kind: Kind::Loot,
                    at: self.ran,
                    text,
                });
            }
        }
        let click_of = |kind: u8| match champion::weapon(kind) {
            champion::SWORD => Some(0),
            champion::HAMMER => Some(2),
            champion::SPEAR => Some(1),
            _ => None,
        };
        let begun = |a: Action| matches!(a, Action::Startup { .. });
        if begun(now.action)
            && (!begun(was.action) || now.action.attack_kind() != was.action.attack_kind())
            && let Some(i) = now.action.attack_kind().and_then(click_of)
        {
            self.tally.swings[i] += 1;
            if self.tally.swings[i] == 1 {
                self.side.push(format!(
                    "f{t} lure reached: click {} first swing t={t}",
                    CLICKS[i].name
                ));
            }
        }
        // A blow landed: something lost health to this body while it swung.
        let landed = evs
            .iter()
            .any(|e| matches!(e.kind, Kind::Dealt | Kind::Kill));
        let kind = now.action.attack_kind().or(was.action.attack_kind());
        if landed && let Some(i) = kind.and_then(click_of) {
            self.tally.hits[i] += 1;
            if self.tally.hits[i] == 1 {
                self.side.push(format!(
                    "f{t} lure reached: click {} first hit t={t}",
                    CLICKS[i].name
                ));
            }
        }
    }

    /// The running totals, once a command and only when they moved.
    pub(crate) fn tell_clicks(&mut self) {
        let now = (self.tally.swings, self.tally.hits);
        if now == self.tally.told {
            return;
        }
        self.tally.told = now;
        // In the order sword, spear, hammer.
        let say = |n: [u32; 3]| format!("sword={} spear={} hammer={}", n[0], n[1], n[2]);
        self.side.push(format!(
            "f{} lure reached: clicks swings {} hits {}",
            self.w.frame,
            say(now.0),
            say(now.1)
        ));
    }
}
