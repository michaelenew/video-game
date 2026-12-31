//! **The morph in the wreck, as the rig sees it** (systems morph cut Z,
//! `docs/world/systems/morph-z.md`): `start underfall morph` (`morph-y` is
//! the same thing under its old name).
//!
//! The rules of *when it eats* and *what a meal lends* are `sim::appetite`;
//! the morph and its feeding are `sim::breed::morph`; **what lies in the wreck,
//! the bag, the morph at heel, the counting of fighting seconds and the words
//! for all of it are `tend::Kept`** (cut N: the game's `--morph` keeps
//! the same one). This file is the rig's face on it: the commands, `take`
//! by `goto`, and the `obs` lines.

use sim::appetite::Virtue;
use sim::fixed::Fx;
use sim::keep::Item;
use sim::math::V3;
use sim::tuning as t;
use tend::walk::Mood;
use tend::{Declined, hunger_word, item_name};

use crate::{Session, bearing_text, err, flat_gap, m};

pub(crate) use tend::Kept as Play;

fn said(d: Declined) -> String {
    err(d.code, d.said, &d.hint)
}

/// How far off `take` will go for a part.
const TAKE_SEEN: f32 = 30.0;

/// `take` refused with nothing to go for: the nearest thing that matches is
/// out of reach (said with its distance), or nothing matching lies about.
fn no_part(args: &[&str], far: Option<(f32, String)>) -> String {
    match far {
        Some((gap, name)) => err(
            "out_of_reach",
            format!("the {name} is {gap:.0} m off, and `take` reaches {TAKE_SEEN:.0} m"),
            "walk closer, then `take`; `obs` gives each part's distance",
        ),
        None if args.is_empty() => err(
            "nothing_near",
            "nothing lies within reach",
            "`obs` lists `part` and `loot` lines",
        ),
        None => err(
            "nothing_near",
            format!("no `{}` lies about here", args.join(" ")),
            "`obs` lists `part` and `loot` lines; `take <name>` goes for the nearest that matches",
        ),
    }
}

/// How far off `obs` lists a part or the cage it can see.
const PART_SIGHT: f32 = 90.0;

/// `take` refused because the morph's bag has no room for a part.
fn bag_full(name: &str) -> String {
    err(
        "bag_full",
        format!("the bag is full, so the {name} stays where it lies"),
        "`feed <n|name>` gives the morph one from the bag (`bag` lists them), then `take` again",
    )
}

impl Session {
    /// Once a frame (`Kept::tick`): the morph at heel, what is underfoot
    /// taken up, the blood the fighter drew and the ward or edge a meal lent.
    /// `hp_before` is the fighter's health going into the frame.
    pub(crate) fn morph_frame(&mut self, before: &sim::World, hp_before: i32) -> Vec<String> {
        match self.morph.as_mut() {
            Some(p) => {
                let mut events = p.tick(before, &self.w, hp_before);
                // Reaching out is its own discovery. The standalone feeding
                // trial still needs hunger measurements.
                if self.camp.is_some() && !before.morphs[0].has {
                    events.clear();
                }
                events
            }
            None => Vec::new(),
        }
    }

    /// Would `obs` list this part, or the cage, now?
    fn part_listed(&self, at: V3) -> bool {
        let up = at.add(V3::new(Fx::ZERO, Fx::ratio(1, 2), Fx::ZERO));
        flat_gap(at, self.w.players[0].pos) <= PART_SIGHT && self.visible(up)
    }

    /// The parts that lie about: the wreck's, and what kills left.
    fn parts_lying(&self) -> Vec<(Item, V3)> {
        let Some(p) = self.morph.as_ref() else {
            return Vec::new();
        };
        if !p.free(&self.w) {
            return Vec::new();
        }
        let fallen = self
            .w
            .loose
            .iter()
            .flatten()
            .filter(|l| matches!(l.item, Item::Trophy(..)))
            .map(|l| (l.item, l.at));
        p.ground.iter().copied().chain(fallen).collect()
    }

    /// Every part, piece and cage `obs` would list now, by name and place:
    /// what goes into the memory of the screen.
    pub(crate) fn things_listed(&self) -> Vec<(String, V3)> {
        let mut out: Vec<(String, V3)> = self
            .parts_lying()
            .into_iter()
            .filter(|(_, at)| self.part_listed(*at))
            .map(|(i, at)| (item_name(i), at))
            .collect();
        if let Some(p) = self.morph.as_ref()
            && self.w.waiting_morph(0).is_some()
            && self.part_listed(p.home)
        {
            out.push(("little pink creature".to_string(), p.home));
        }
        if self.camp.is_some() {
            out.extend(
                sim::wreck::ground(&self.w)
                    .into_iter()
                    .filter(|(_, at)| self.piece_listed(*at))
                    .map(|(p, at)| (p.name().to_string(), at)),
            );
        }
        out
    }

    /// Has the tester been shown the thing of this name at this place: listed
    /// before, or listed now? Nothing is said of one that has not.
    fn known_thing(&self, name: &str, at: V3, listed_now: bool) -> bool {
        let o = self.w.map_origin();
        listed_now
            || self
                .mem
                .thing_seen(name, m(at.x.add(o.x)), m(at.z.add(o.z)))
    }

    /// What a hunter can see in Story. Keep the measured readout in the lab.
    fn companion(p: &Play) -> &'static str {
        match p.walker.greeting() {
            Some(t) if t < 0.75 => "The little creature rises toward your hand.",
            Some(t) if t < 1.5 => "The little creature rubs its cheek against your palm.",
            Some(_) => "It floats out beside you, looking up.",
            None => match p.walker.mood {
                Mood::Hiding if p.walker.covered => "The little creature ducks behind cover.",
                Mood::Hiding => "The little creature hangs back, low.",
                Mood::Caution => "The little creature stays low, watching.",
                Mood::Wary => "The little creature tucks in behind you.",
                Mood::Safe if p.walker.wandering() => "The little creature noses around nearby.",
                Mood::Safe => "The little creature follows.",
            },
        }
    }

    /// `bag`, `feed <n>`, `morph`.
    pub(crate) fn morph_cmd(&mut self, cmd: &str, args: &[&str]) -> String {
        let Some(p) = self.morph.as_mut() else {
            return err("no_morph", "you have no morph", "`start underfall morph`");
        };
        if !p.free(&self.w) {
            return "Nothing follows you.".into();
        }
        match cmd {
            "bag" => p.bag_text(&self.w),
            "morph" if self.w.progression_class(0) => Self::companion(p).into(),
            "morph" => p.morph_text(&self.w),
            _ => {
                let mut walked = String::new();
                // The cage within `take`'s 30 m but out of reach: go to it, as `take`
                // goes to a part, and feed on arrival.
                let first = p.feed(&self.w, args);
                let first = match first {
                    Err(d) if d.code == "nothing_here" || d.code == "hiding" => {
                        // The cage, or where it hides: gone to, as a part is.
                        // (It hides only once it is out, and then it has been
                        // told where to: `Kept::hiding_from`.)
                        let hiding = d.code == "hiding";
                        let (spot, going) = if hiding {
                            (p.at, "to where the morph hides")
                        } else {
                            (p.home, "to the cage")
                        };
                        let gap = flat_gap(spot, self.w.players[0].pos);
                        // The distance to a cage never seen is not told.
                        if !hiding && !self.known_thing("cage", spot, self.part_listed(spot)) {
                            Err(Declined {
                                said: "there is nothing here to feed".into(),
                                ..d
                            })
                        } else if gap <= TAKE_SEEN {
                            let goal = [
                                "goto".to_string(),
                                format!("{:.1}", m(spot.x)),
                                format!("{:.1}", m(spot.z)),
                                "8s".to_string(),
                            ];
                            let words: Vec<&str> = goal.iter().map(String::as_str).collect();
                            let mut go = self.do_intent(&words);
                            for _ in 0..8 {
                                let p = self.morph.as_ref().expect("a morph");
                                let me = self.w.players[0].pos;
                                // At the cage as before; after a morph in
                                // hiding through whatever wakes the walk, to
                                // where it is now.
                                let goal = if hiding {
                                    if p.hiding_from(&self.w, me).is_none() {
                                        break;
                                    }
                                    [
                                        goal[0].clone(),
                                        format!("{:.1}", m(p.at.x)),
                                        format!("{:.1}", m(p.at.z)),
                                        goal[3].clone(),
                                    ]
                                } else if p.there(&self.w, me) || !self.woke_by_news() {
                                    break;
                                } else {
                                    goal.clone()
                                };
                                let goal: Vec<&str> = goal.iter().map(String::as_str).collect();
                                go = self.do_intent(&goal);
                            }
                            walked = format!("going {going} ({gap:.0} m).\n{go}\n");
                            let p = self.morph.as_mut().expect("a morph");
                            p.feed(&self.w, args)
                        } else {
                            Err(d)
                        }
                    }
                    other => other,
                };
                let said = format!("{walked}{}", first.unwrap_or_else(said));
                // **A feeding is an input**: it rides the next frame, which is
                // taken here so that the reply is of a morph that has eaten
                // (`feed` then `morph` is one thing to a player).
                for _ in 0..32 {
                    if !self.morph.as_ref().is_some_and(|p| p.pending()) {
                        break;
                    }
                    let _ = self.raw(0, 1, false, None);
                }
                said
            }
        }
    }

    /// `take [name]`: reach for the nearest part (one whose name holds every
    /// word) within [`TAKE_SEEN`], by walking to its spot -- a part is taken
    /// by getting within `KeepPartReach`, and `goto` leaves you inside it.
    /// A part already in reach was taken as you came. Not for the Novice's
    /// wreck, which is `take` in `loot_c`.
    pub(crate) fn morph_take(&mut self, args: &[&str]) -> String {
        let Some(p) = self.morph.as_ref() else {
            return err("no_loot", "nothing to take here", "`start underfall morph`");
        };
        let me = self.w.players[0].pos;
        let want: Vec<String> = args.iter().map(|a| a.to_lowercase()).collect();
        let mut best: Option<(f32, Item, V3)> = None;
        // The nearest that matches but is beyond `TAKE_SEEN`, if none is near.
        let mut far: Option<(f32, String)> = None;
        for (item, at) in self.parts_lying() {
            let name = item_name(item);
            if !self.known_thing(&name, at, self.part_listed(at)) {
                continue;
            }
            if !want.iter().all(|w| name.contains(w.as_str())) {
                continue;
            }
            let gap = flat_gap(at, me);
            if gap <= TAKE_SEEN {
                if best.is_none_or(|(g, ..)| gap < g) {
                    best = Some((gap, item, at));
                }
            } else if far.as_ref().is_none_or(|f| gap < f.0) {
                far = Some((gap, name));
            }
        }
        let Some((gap, item, at)) = best else {
            // A bare interaction is local. A remembered trophy back in
            // camp should not answer a search beside a different kill.
            return no_part(args, if args.is_empty() { None } else { far });
        };
        if !p.seat(&self.w).has_room() {
            return bag_full(&item_name(item));
        }
        let (x, z) = (m(at.x), m(at.z));
        let go = self.do_intent(&["goto", &format!("{x:.1}"), &format!("{z:.1}"), "8s"]);
        format!("going for the {} ({gap:.0} m).\n{go}", item_name(item))
    }

    /// **`take [name]` for the Novice with the morph**: the nearest thing,
    /// piece or part, whose name holds every word. A piece within reach is the
    /// Novice's `take` as ever (`camp_take`, the world's own rule); anything
    /// else is gone for, as `morph_take` goes for a part. A part is taken as
    /// you get to it, and a piece is taken on arrival too: one `take <name>`
    /// both walks and takes (the frame the piece lands on is stepped inside
    /// the command, `camp_take_at`).
    pub(crate) fn take_any(&mut self, args: &[&str]) -> String {
        let want: Vec<String> = args.iter().map(|a| a.to_lowercase()).collect();
        let named = |name: &str| want.iter().all(|w| name.contains(w.as_str()));
        // A piece in reach that the words name, nearest or not.
        if self
            .w
            .piece_within_reach(0)
            .is_some_and(|(_, p)| named(p.name()))
            || !args.is_empty() && self.named_in_reach(args).is_some()
        {
            return self.camp_take_at(args, true);
        }
        let me = self.w.players[0].pos;
        if self.morph.is_none() {
            return self.camp_take(args);
        }
        // (gap, name, where, is a piece)
        let mut best: Option<(f32, String, V3, bool)> = None;
        // The nearest that matches but is beyond `TAKE_SEEN`.
        let mut far: Option<(f32, String)> = None;
        let parts = self
            .parts_lying()
            .into_iter()
            .map(|(i, at)| (item_name(i), at, false));
        let pieces = sim::wreck::ground(&self.w)
            .into_iter()
            .map(|(pc, at)| (pc.name().to_string(), at, true));
        for (name, at, piece) in parts.chain(pieces) {
            let gap = flat_gap(at, me);
            let listed = if piece {
                self.piece_listed(at)
            } else {
                self.part_listed(at)
            };
            if !named(&name) || !self.known_thing(&name, at, listed) {
                continue;
            }
            if gap > TAKE_SEEN {
                if far.as_ref().is_none_or(|f| gap < f.0) {
                    far = Some((gap, name));
                }
            } else if best.as_ref().is_none_or(|b| gap < b.0) {
                best = Some((gap, name, at, piece));
            }
        }
        let Some((gap, name, at, piece)) = best else {
            // An unqualified interaction is local. A remembered piece back at
            // the wreck only matters when the player specifically names it.
            return no_part(args, if args.is_empty() { None } else { far });
        };
        // A part goes in the morph's bag; a full bag leaves it where it lies
        // (the world's own rule), so going for it would be a walk to nothing.
        if !piece
            && !self
                .morph
                .as_ref()
                .is_some_and(|p| p.seat(&self.w).has_room())
        {
            return bag_full(&name);
        }
        let (x, z) = (m(at.x), m(at.z));
        let goal = [
            "goto".to_string(),
            format!("{x:.1}"),
            format!("{z:.1}"),
            "8s".to_string(),
        ];
        let goal: Vec<&str> = goal.iter().map(String::as_str).collect();
        let mut go = self.do_intent(&goal);
        if !piece {
            return format!("going for the {name} ({gap:.0} m).\n{go}");
        }
        // A part picked up on the way wakes the walk (`ev loot picked up ...`) short of
        // the piece: that is not an arrival, so carry on to it, a few times.
        for _ in 0..4 {
            let here = self
                .w
                .piece_within_reach(0)
                .is_some_and(|(_, p)| named(p.name()));
            if here || !self.woke_by_news() {
                break;
            }
            go = self.do_intent(&goal);
        }
        // A piece is taken on arrival, as a part is: the take is asked for
        // now and its frame stepped. A walk that stopped short (a part taken
        // on the way wakes it) leaves the named piece out of reach: then say so.
        let here = self
            .w
            .piece_within_reach(0)
            .is_some_and(|(_, p)| named(p.name()))
            || !args.is_empty() && self.named_in_reach(args).is_some();
        if !here {
            return format!(
                "going for the {name} ({gap:.0} m).\n{go}\n`take` again once you are there."
            );
        }
        let taken = self.camp_take_at(args, true);
        format!("going for the {name} ({gap:.0} m).\n{go}\n{taken}")
    }

    /// The walk just run stopped for news rather than arriving: a part picked
    /// up on the way (`loot`) or something seen (`seen`) wakes it short of
    /// where it was going.
    fn woke_by_news(&self) -> bool {
        self.chain
            .woke
            .as_deref()
            .is_some_and(|w| w.starts_with("woke: loot ") || w.starts_with("woke: seen "))
    }

    /// The morph's and the wreck's lines in `obs`.
    pub(crate) fn morph_text(&self) -> String {
        let Some(p) = self.morph.as_ref() else {
            return String::new();
        };
        let me = self.w.players[0].pos;
        let seat = p.seat(&self.w);
        let free = p.free(&self.w);
        if !free {
            let Some(at) = self.w.waiting_morph(0) else {
                return String::new();
            };
            if self.w.can_befriend(0) {
                return "\nThe pink creature looks up. Hold out your hand (`take`).".into();
            }
            return if self.part_listed(at) {
                format!(
                    "\nA little pink creature bobs above a glow by the broken wagon, {}.",
                    bearing_text(self.off_look(at.sub(me)))
                )
            } else {
                String::new()
            };
        }
        let mut out = String::new();
        let mut seen: Vec<(f32, String)> = Vec::new();
        // A part is taken into the bag, and a full bag leaves it where it lies
        // (`take` refuses it for that): say so in its line, while it holds.
        let room = seat.has_room();
        let full = if room { "" } else { " (bag full)" };
        // What a kill left on the floor (`World::loose`, the sim's own).
        let fallen = self
            .w
            .loose
            .iter()
            .flatten()
            .filter(|l| matches!(l.item, Item::Trophy(..)))
            .map(|l| (l.item, l.at));
        for (item, at) in p.ground.iter().copied().chain(fallen) {
            let at = &at;
            let item = &item;
            let gap = flat_gap(*at, me);
            if !self.part_listed(*at) {
                continue;
            }
            seen.push((
                gap,
                format!(
                    "\npart {} d{gap:.0} {} @{:.1},{:.1}{full}",
                    item_name(*item),
                    bearing_text(self.off_look(at.sub(me))),
                    m(at.x),
                    m(at.z)
                ),
            ));
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.extend(seen.into_iter().map(|s| s.1));
        if free {
            if self.w.progression_class(0) {
                out.push('\n');
                out.push_str(Self::companion(p));
                if p.walker.greeting().is_none()
                    && !p.walker.low()
                    && seat.carried() > 0
                    && seat.ask().is_ok()
                    && tend::flat(p.at, me) <= t::morph_reach()
                {
                    out.push_str(" It eyes your pack (`feed 1`).");
                }
                return out;
            }
            let gap = flat_gap(p.at, me);
            let (step, n) = (seat.appetite.step(), t::morph_steps().max(1));
            let pose = if seat.appetite.hungry() {
                if seat.carried() == 0 {
                    "hungry, nothing in your pack to give it"
                } else {
                    "hungry, eyes on your pack: it will eat"
                }
            } else {
                "not hungry"
            };
            // The hunger word and its step, so `obs` shows it without `morph`
            // (`tend::hunger_word`, the same words `morph` gives).
            let hunger = format!("{} ({step} of {n})", hunger_word(step, n));
            // Where its mood has it (`tend::walk`).
            let doing = match p.walker.mood {
                Mood::Safe if p.walker.wandering() => "sniffs about, follows",
                Mood::Safe => "follows",
                Mood::Wary => "wary, tucked behind you",
                Mood::Hiding if p.walker.covered => "hidden behind cover",
                Mood::Hiding => "hiding well back, low",
                Mood::Caution => "waiting before it comes out",
            };
            out.push_str(&format!(
                "\nmorph d{gap:.1} {} {doing}: {hunger}; {pose}",
                bearing_text(self.off_look(p.at.sub(me)))
            ));
            if let Some(l) = seat.lent.filter(|l| l.holds(self.w.frame)) {
                out.push_str(&format!(
                    "\nlent: {} {}s left",
                    match l.virtue {
                        Virtue::Ward => "a ward on you",
                        Virtue::Edge => "an edge on your blows",
                    },
                    l.left(self.w.frame) / 60
                ));
            }
        }
        out
    }
}
