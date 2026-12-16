//! **Systems cut B in `play`: the Novice's pack and the wreck's finds.**
//! What the rules are is `sim::scavenge`; this is only how a tester is told
//! of them and asks for them (`pack`, `use <n>`, `drop <n>`, and the finds
//! on the screen in `obs`).

use sim::fixed::Fx;
use sim::math::V3;
use sim::scavenge::{self, Armed, Find, Lying};

use crate::{Session, bearing_text, err, m};

impl Session {
    /// Once a frame: a find underfoot is taken if the pack has a place.
    /// Returns what to say.
    pub(crate) fn pick_up(&mut self) -> Vec<String> {
        let Some(g) = self.gear.as_mut() else {
            return Vec::new();
        };
        let at = self.w.players[0].pos;
        let under = scavenge::underfoot(&self.wreck, at);
        if under != self.skip {
            // Stepped off what was refused, or onto something else.
            if self.skip.is_some() && under.is_none() {
                self.skip = None;
            }
        }
        let Some(k) = under else {
            self.skip = None;
            return Vec::new();
        };
        if self.skip == Some(k) {
            return Vec::new();
        }
        let Some(l) = self.wreck[k] else {
            return Vec::new();
        };
        match g.take(l.find) {
            Ok(slot) => {
                self.wreck[k] = None;
                vec![format!(
                    "you pick up the {} (pack {}): {}",
                    l.find.name(),
                    slot + 1,
                    l.find.what()
                )]
            }
            Err(why) => {
                self.skip = Some(k);
                vec![format!("there is {} here, but {why}", l.find.name())]
            }
        }
    }

    /// `pack`: what is carried, what is lent, what the Novice may press.
    pub(crate) fn pack_text(&self) -> Option<String> {
        let g = self.gear.as_ref()?;
        let mut out = format!("pack ({} of {}):", g.carried(), g.room());
        for (k, held) in g.pack.iter().enumerate().take(g.room()) {
            match held {
                Some(f) => out.push_str(&format!(" [{}] {}", k + 1, f.name())),
                None => out.push_str(&format!(" [{}] -", k + 1)),
            }
        }
        match g.lent {
            Some(l) => out.push_str(&format!(
                " | lent: {} x{} for {:.0}s",
                l.find.name(),
                l.charges,
                l.left as f32 / 60.0
            )),
            None => out.push_str(" | lent: nothing"),
        }
        Some(out)
    }

    /// The finds on the screen, nearest first, for `obs`.
    pub(crate) fn scrap_text(&self) -> String {
        if self.gear.is_none() {
            return String::new();
        }
        let me = self.w.players[0].pos;
        let mut seen: Vec<(f32, usize, Lying)> = Vec::new();
        for (k, l) in self.wreck.iter().enumerate() {
            let Some(l) = l else { continue };
            let up = V3::new(l.at.x, l.at.y.add(Fx::ratio(1, 2)), l.at.z);
            let to = l.at.sub(me);
            let gap = m(V3::new(to.x, Fx::ZERO, to.z).flat_len());
            // On the screen, or at your feet (below the bottom of it).
            if gap > 6.0 && !self.visible(up) {
                continue;
            }
            seen.push((gap, k, *l));
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut out = String::new();
        for (gap, k, l) in seen.into_iter().take(6) {
            let to = l.at.sub(me);
            out.push_str(&format!(
                "\nf{k} {} d{gap:.1} {} @{:.1},{:.1} y{:.1}",
                l.find.name(),
                bearing_text(self.off_look(to)),
                m(l.at.x),
                m(l.at.z),
                m(l.at.y)
            ));
        }
        if let Some(p) = self.pack_text() {
            out.push('\n');
            out.push_str(&p);
        }
        out
    }

    /// `kit` for the Novice: what is masked, and what is lent.
    pub(crate) fn scrap_kit(&self) -> Option<String> {
        let g = self.gear.as_ref()?;
        let mut out = String::from(
            "novice buttons: lmb sword | space jump | shift dodge | crouch | w a s d\n  masked (a class has these, you do not): rmb mmb q e side1 side2 f r\n  a find lends one of them back, armed with `use <n>`, and is used up doing so:",
        );
        for f in Find::ALL {
            out.push_str(&format!("\n  {:<9} {}", f.name(), f.what()));
        }
        if let Some(p) = self.pack_text() {
            out.push('\n');
            out.push_str(&p);
        }
        let _ = g;
        Some(out)
    }

    /// `pack`, `use <n>`, `drop <n>`.
    pub(crate) fn gear_cmd(&mut self, cmd: &str, args: &[&str]) -> String {
        if self.gear.is_none() {
            return err(
                "no_pack",
                "this scenario has no pack",
                "`start underfall-b`",
            );
        }
        if cmd == "pack" {
            return self.pack_text().unwrap_or_default();
        }
        let slot = match args.first().and_then(|a| a.parse::<usize>().ok()) {
            Some(n) if n >= 1 => n - 1,
            _ => {
                return err(
                    "usage",
                    format!("{cmd} wants a place number"),
                    "`pack` shows them; e.g. `use 1`",
                );
            }
        };
        let g = self.gear.as_mut().unwrap();
        if cmd == "drop" {
            return match g.drop_slot(slot) {
                Err(why) => err("nothing", why, "`pack`"),
                Ok(f) => {
                    let at = self.w.players[0].pos;
                    let free = self.wreck.iter().position(|w| w.is_none());
                    match free {
                        Some(k) => {
                            self.wreck[k] = Some(Lying { find: f, at });
                            self.skip = Some(k);
                            format!("you put the {} down here", f.name())
                        }
                        None => format!("you throw the {} away", f.name()),
                    }
                }
            };
        }
        if g.pack.get(slot).copied().flatten() == Some(Find::Resin)
            && self.w.players[0].health >= self.w.players[0].full_health()
        {
            return err(
                "unhurt",
                "you are not hurt; the resin keeps",
                "use it when you are",
            );
        }
        match g.arm(slot) {
            Err(why) => err("cannot_use", why, "`pack`"),
            Ok(Armed::Mend(n)) => {
                let me = &mut self.w.players[0];
                let was = me.health;
                me.health = (me.health + n).min(me.full_health());
                format!("you use the resin: hp {was} -> {}", me.health)
            }
            Ok(Armed::Lent(l)) => format!(
                "the {} is lent to you: {} for {} uses or {:.0}s",
                l.find.name(),
                match l.find {
                    Find::Lance => "rmb is a spear thrust",
                    Find::Mallet => "mmb is a hammer swing",
                    _ => "e is a rush",
                },
                l.charges,
                l.left as f32 / 60.0
            ),
        }
    }
}
