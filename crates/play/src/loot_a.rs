//! **The Novice and the caravan's wreck, as the rig sees them** (systems cut
//! A, `docs/world/systems/cut-a.md`): `start underfall novice-a`.
//!
//! The kit and its rules are `sim::novice`; this is the part that is the
//! player's own game's -- what lies where, what is carried, `take` and `gear`
//! -- the way `game::bag` is outside the world.

use sim::fixed::Fx;
use sim::math::V3;
use sim::novice::{Armour, Broke, Gear, Kit, Weapon};
use sim::tuning as t;

use crate::{Ev, Kind, Session, bearing_text, flat_gap, m};

/// A wreck's contents, in the Underfall's own coordinates on the Lip: the
/// wagon went over the edge of the carrier's road, and what it threw lies
/// scattered back from the rim.
const WRECK: [(Gear, i32, i32); 4] = [
    (Gear::Armour(Armour::Jerkin), -14, 8),
    (Gear::Weapon(Weapon::Spear), -2, -6),
    (Gear::Weapon(Weapon::Maul), 14, -14),
    (Gear::Armour(Armour::Mail), 30, -26),
];

/// What a Novice session holds.
pub(crate) struct Novice {
    pub kit: Kit,
    /// What lies about, and where.
    pub ground: Vec<(Gear, V3)>,
}

impl Novice {
    pub fn wake(w: &sim::World) -> Novice {
        let terrain = w.terrain();
        let ground = WRECK
            .iter()
            .map(|&(g, x, z)| {
                let (x, z) = (Fx::from_int(x), Fx::from_int(z));
                let y =
                    terrain.ground_under(V3::new(x, w.players[0].pos.y.add(Fx::from_int(4)), z));
                (g, V3::new(x, y, z))
            })
            .collect();
        Novice {
            kit: Kit::default(),
            ground,
        }
    }
}

fn say(b: Broke) -> String {
    match b {
        Broke::Weapon(Weapon::Spear) => "your spear's shaft splinters; you are bare-handed".into(),
        Broke::Weapon(Weapon::Maul) => "the maul's head works loose and flies; bare-handed".into(),
        Broke::Armour(Armour::Jerkin) => "the jerkin splits at the seams and falls off".into(),
        Broke::Armour(Armour::Mail) => "the mail coat's rings pop; you shrug it off".into(),
    }
}

impl Session {
    /// A frame's buttons as a Novice's hands can press them; `Ev`s for what broke.
    pub(crate) fn novice_hands(&mut self, bits: u16, evs: &mut Vec<Ev>) -> u16 {
        let Some(n) = self.novice.as_mut() else {
            return bits;
        };
        let (bits, broke) = n.kit.press(bits);
        if let Some(b) = broke {
            evs.push(Ev {
                kind: Kind::Task,
                at: self.ran,
                text: say(b),
            });
        }
        bits
    }

    /// A hit that landed this frame: the share the armour turned is given back.
    pub(crate) fn novice_armour(&mut self, before_hp: i32, evs: &mut Vec<Ev>) {
        let Some(n) = self.novice.as_mut() else {
            return;
        };
        let hp = self.w.players[0].health;
        if hp <= 0 || hp >= before_hp {
            return;
        }
        let (back, broke) = n.kit.soak(before_hp - hp);
        let full = self.w.players[0].full_health();
        self.w.players[0].health = (hp + back).min(full);
        if back > 0 {
            evs.push(Ev {
                kind: Kind::Task,
                at: self.ran,
                text: format!("armour turned {back} of {}", before_hp - hp),
            });
        }
        if let Some(b) = broke {
            evs.push(Ev {
                kind: Kind::Task,
                at: self.ran,
                text: say(b),
            });
        }
    }

    /// **What a blow did this frame**, as a Novice lands it: what the creature
    /// lost is given back in part when the hands are bare.
    pub(crate) fn novice_blows(&mut self, before: &sim::World) {
        let Some(n) = self.novice.as_ref() else {
            return;
        };
        let lands = n.kit.landing();
        if lands >= 100 {
            return;
        }
        for (k, was) in before.monsters.iter().enumerate() {
            if let (Some(was), Some(now)) = (was, self.w.monsters[k].as_mut())
                && now.health < was.health
                && now.health > 0
            {
                let lost = was.health - now.health;
                now.health += lost * (100 - lands) / 100;
            }
        }
        for (k, was) in before.critters.all.iter().enumerate() {
            let now = &mut self.w.critters.all[k];
            if now.health < was.health && now.health > 0 {
                let lost = (was.health - now.health) as i32;
                now.health += (lost * (100 - lands) / 100) as i16;
            }
        }
    }

    /// `take`: the nearest thing within reach, in place of what is held in its slot.
    pub(crate) fn take_cmd(&mut self) -> String {
        let me = self.w.players[0].pos;
        let reach = t::pickup_reach().to_f32_for_render().max(2.0) + 1.0;
        let Some(n) = self.novice.as_mut() else {
            return crate::err(
                "no_loot",
                "nothing to take here",
                "`start underfall novice-a`",
            );
        };
        let near = n
            .ground
            .iter()
            .enumerate()
            .map(|(i, (_, at))| (i, flat_gap(*at, me)))
            .filter(|(_, d)| *d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, _)) = near else {
            return crate::err(
                "nothing_near",
                "nothing within reach",
                "walk to a `loot` line from `obs` (within 3 m) and `take`",
            );
        };
        let (gear, at) = n.ground.remove(i);
        let dropped = n.kit.take(gear);
        let mut out = format!("took the {}.", gear.name());
        if let Some(old) = dropped {
            out.push_str(&format!(" Set down the {}.", old.name()));
            n.ground.push((old, at));
        }
        out.push('\n');
        out.push_str(&self.gear_text());
        out
    }

    /// What is held, and how much is left of it.
    pub(crate) fn gear_text(&self) -> String {
        let Some(n) = self.novice.as_ref() else {
            return crate::err("no_loot", "no gear", "`start underfall novice-a`");
        };
        let (w, a) = n.kit.left();
        let weapon = match (n.kit.weapon, w) {
            (Some(Weapon::Spear), Some(l)) => format!("guard's spear on lmb (~{l} swings left)"),
            (Some(Weapon::Maul), Some(l)) => {
                format!("wheelwright's maul on lmb (~{l} swings left)")
            }
            _ => "bare hands on lmb (the plain swing)".into(),
        };
        let armour = match (n.kit.armour, a) {
            (Some(Armour::Jerkin), Some(l)) => {
                format!(
                    "boiled jerkin: turns {}% of each hit (~{l} more damage)",
                    t::novice_jerkin_soak()
                )
            }
            (Some(Armour::Mail), Some(l)) => format!(
                "mail coat: turns {}% of each hit (~{l} more damage); dodge ready again only {} frames after one",
                t::novice_mail_soak(),
                t::novice_mail_lock()
            ),
            _ => "no armour".into(),
        };
        format!(
            "gear: {weapon}; {armour}. buttons: lmb, dodge, jump, crouch; q e rmb mmb are not yours yet"
        )
    }

    /// `loot` lines for `obs`: what lies about and is on the screen.
    pub(crate) fn loot_text(&self) -> String {
        let Some(n) = self.novice.as_ref() else {
            return String::new();
        };
        let me = self.w.players[0].pos;
        let reach = t::pickup_reach().to_f32_for_render().max(2.0) + 1.0;
        let mut seen: Vec<(f32, String)> = Vec::new();
        for (g, at) in &n.ground {
            let gap = flat_gap(*at, me);
            if gap > 70.0 || !self.visible(at.add(V3::new(Fx::ZERO, Fx::ratio(1, 4), Fx::ZERO))) {
                continue;
            }
            let off = self.off_look(at.sub(me));
            seen.push((
                gap,
                format!(
                    "\nloot {} d{gap:.0} {} @{:.1},{:.1}{}",
                    g.name(),
                    bearing_text(off),
                    m(at.x),
                    m(at.z),
                    if gap <= reach { " (take)" } else { "" }
                ),
            ));
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        seen.into_iter().map(|s| s.1).collect()
    }

    /// `kit`, for the Novice: what the buttons do now.
    pub(crate) fn novice_kit(&self) -> String {
        let Some(n) = self.novice.as_ref() else {
            return String::new();
        };
        let (name, button) = match n.kit.weapon {
            None => ("Sword (bare-handed plain swing)", sim::Input::LEFT),
            Some(Weapon::Spear) => ("Spear", sim::Input::RIGHT),
            Some(Weapon::Maul) => ("Hammer", sim::Input::MIDDLE),
        };
        let mv = sim::moves::get(self.class, {
            let kit = hunt::duel::Kit::learn(self.class);
            kit.iter()
                .find(|t| t.bits == button)
                .map(|t| t.kind)
                .unwrap_or_else(|| kit.iter().next().map(|t| t.kind).unwrap())
        });
        format!(
            "Novice buttons: lmb {name} {}/{}/{} dmg{} reach{:.1}\n  dodge=shift jump=space crouch; nothing else is bound yet\n  {}",
            mv.startup,
            mv.active,
            mv.recovery,
            mv.damage * n.kit.landing() / 100,
            mv.reach.to_f32_for_render(),
            self.gear_text()
        )
    }
}
