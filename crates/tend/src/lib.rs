//! **The morph in the wreck, as one thing the rig and the game both read**
//! (systems morph cut N; it was `play/src/morph.rs` until the game wanted it,
//! cuts H, M, Y, Z in `docs/world/systems/`).
//!
//! **The morph is in the `World`** since 2026-12-16 (`sim::morph_seat`,
//! `docs/world/systems/bytes-plan-morph.md`): its body, how hungry it is, what
//! it has eaten, what a meal lent, the bag, and everything that decides an
//! outcome -- the counting of fighting seconds, a feeding, the lent edge and
//! ward -- is applied *inside* `advance`, so a rollback or a second machine
//! sees all of it. This crate is a **reader** of it, as `sim::wreck` is of the
//! kit. What it keeps is what decides only what is said and drawn:
//!
//! - the **level setup**: the cage, the parts lying round it (`ground`; a part
//!   taken goes into the world's bag), where the morph at heel walks;
//! - the **words**: what a feeding changed, a part taken, a feeding refused,
//!   hunger said as it rises, a ward that turned a hit;
//! - **counters** that are told and decide nothing: refusals, blows, the
//!   seconds fought in all.
//!
//! A feeding is **an input**: [`Kept::feed_at`] works out the reply from the
//! world as it will be (the same rule, run on a copy of the seat), queues
//! `Travel::feed(item)` ([`Kept::word`]), and the driver sends it on the next
//! frame, where the world eats it -- or, if it cannot (a part it does not
//! carry), does nothing.
//!
//! Fixed point only, and the words are `String`s: this is run once a frame
//! on a handful of integers and allocates only when a thing is said.

pub mod walk;

use sim::World;
use sim::appetite::Virtue;
use sim::breed::cross::TrophyKind;
use sim::breed::morph::{Line, Morph};
use sim::fixed::Fx;
use sim::input::{Destination, Travel};
use sim::keep::Item;
use sim::math::V3;
use sim::morph_seat::{MorphSeat, WRECK};
pub use sim::morph_seat::{STAND_IN, donor_genome, stood_in_by};
use sim::species::{self, SpeciesId};
use sim::tuning as t;

/// Where the cage stands, in whole map metres (x, z), on the Underfall's
/// open south side beside the parts (`sim::underfall::wreck::PARTS`, which
/// part is which is `sim::morph_seat::WRECK`).
pub const CRATE: (i32, i32) = (-36, 83);

/// Why a feeding did not happen: the one shape every refusal takes
/// (`code`, what, and what to say instead).
#[derive(Clone, Debug)]
pub struct Declined {
    pub code: &'static str,
    pub said: String,
    pub hint: String,
}

fn declined(code: &'static str, said: impl Into<String>, hint: impl Into<String>) -> Declined {
    Declined {
        code,
        said: said.into(),
        hint: hint.into(),
    }
}

/// What a morph session keeps outside the world: the level's setup and what
/// is only told.
#[derive(Clone)]
pub struct Kept {
    /// The seat whose morph this is (the fighter).
    pub seat: usize,
    /// The hunger step last told to the player, so each rise is said once.
    pub told: i32,
    pub ground: Vec<(Item, V3)>,
    /// Which of `sim::morph_seat::WRECK` each of `ground` is, by index: so
    /// what the world says was taken ([`MorphSeat::taken`]) comes off it.
    which: Vec<u8>,
    /// The cage.
    pub home: V3,
    /// Where the morph at heel is, once it is out.
    pub at: V3,
    /// How it walks and feels ([`walk`]); `at` is where it stands.
    pub walker: walk::Walker,
    /// The mood it changed to this frame, if it did, for whoever tells it:
    /// taken by the rig, ignored by the game, whose picture says it.
    pub word_of_mood: Option<walk::Word>,
    pub refusals: u32,
    /// Blows landed on creatures since it woke (told by `morph`, for pacing).
    pub blows: u32,
    /// Whether last frame drew blood (a blow still landing).
    pub struck: bool,
    /// Seconds counted since it woke, in all (the world counts them; this
    /// only tallies for the telling).
    pub fought: u32,
    /// Whether a part is picked up by walking onto it (the rig), or only
    /// when asked for ([`Kept::take_near`], the game's key).
    pub walk_over: bool,
    /// What the next frames send: a feeding, as the word it is.
    /// A take also says which part it is expected to be (the sim finds it:
    /// the nearest, as [`Kept::take_near`] does), for the bag as it will be.
    words: Vec<(Travel, Option<Item>)>,
}

impl Kept {
    /// **Wake the morph in seat 0**: a young formless one, caged, and the
    /// wreck's parts laid round it. The seat is set in the world by the first
    /// word it sends ([`Travel::MORPH`]), on the first frame, so that a tape
    /// of the run reproduces it.
    pub fn wake(w: &World, walk_over: bool) -> Kept {
        let terrain = w.terrain();
        let me = w.players[0].pos;
        // Map metres to the world's own coordinates (`World::map_origin`).
        let origin = w.map_origin();
        let place = |mx: i32, mz: i32| {
            let (x, z) = (
                Fx::from_int(mx).sub(origin.x),
                Fx::from_int(mz).sub(origin.z),
            );
            let y = terrain.ground_under(V3::new(x, me.y.add(Fx::from_int(40)), z));
            V3::new(x, y, z)
        };
        let home = place(CRATE.0, CRATE.1);
        // The parts lie where the sim says (`sim::underfall::wreck::parts`).
        let lying = sim::underfall::wreck::parts();
        Kept {
            seat: 0,
            told: 0,
            ground: WRECK
                .iter()
                .zip(lying)
                .map(|(&item, at)| (item, at.sub(origin)))
                .collect(),
            which: (0..WRECK.len() as u8).collect(),
            home,
            at: home,
            walker: walk::Walker::default(),
            word_of_mood: None,
            refusals: 0,
            blows: 0,
            struck: false,
            fought: 0,
            walk_over,
            // The world wakes the morph on a word, so that a tape has it.
            words: vec![(Travel::MORPH, None)],
        }
    }

    /// The morph's seat, **as the world will have it once the words queued
    /// here have been sent**: a feeding or a part handed over takes a frame to
    /// land, and the player is told of it at once. What is in the world is
    /// all that decides; this is the same seat with the words run on a copy.
    pub fn seat(&self, w: &World) -> MorphSeat {
        let mut s = w.morphs[self.seat.min(sim::state::MAX_PLAYERS - 1)];
        if !s.has && self.words.iter().any(|(w, _)| *w == Travel::MORPH) {
            s = MorphSeat::wake(self.seat);
        }
        for (word, took) in &self.words {
            match word.destination() {
                Some(Destination::Take) => {
                    if let Some(i) = took {
                        s.put(*i);
                    }
                }
                Some(Destination::Feed(i)) => {
                    let _ = s.feed(i, w.frame.wrapping_add(1));
                }
                _ => {}
            }
        }
        s
    }

    /// Out of the cage, and at heel: it has eaten.
    pub fn free(&self, w: &World) -> bool {
        let s = self.seat(w);
        s.has && s.appetite.fed
    }

    /// The word the next frame carries, if a feeding is waiting to be sent:
    /// the driver puts it on the wire.
    pub fn word(&mut self) -> Travel {
        if self.words.is_empty() {
            Travel::NONE
        } else {
            self.words.remove(0).0
        }
    }

    /// Whether a feeding is queued and not yet sent.
    pub fn pending(&self) -> bool {
        !self.words.is_empty()
    }

    /// The help-text tag.
    pub fn tag(&self) -> char {
        'z'
    }

    /// What it has eaten most of (the one eaten last on a tie), if it has
    /// eaten.
    pub fn leaning(&self, w: &World) -> Option<(SpeciesId, u32)> {
        self.seat(w).leaning()
    }

    /// What it is, by name: its egg's creature, or what it leans toward.
    pub fn kind(&self, w: &World) -> String {
        let s = self.seat(w);
        if s.morph.of != Morph::UNFORMED {
            species_name(SpeciesId(s.morph.of))
        } else if let Some((s, _)) = s.leaning() {
            format!("thing leaning {}", species_name(s))
        } else {
            "formless thing".to_string()
        }
    }

    /// Whether the cage, or the morph at heel, is within reach of `me`.
    pub fn there(&self, w: &World, me: V3) -> bool {
        self.free(w) || flat(self.home, me).raw() <= t::morph_reach().raw()
    }

    /// `item` is a part taken up from the wreck's floor: a take word, which
    /// names nothing -- the world finds the part and puts it in the bag -- and
    /// said. (A kill's part is the sim's: it puts it in the bag itself.)
    fn pick(&mut self, item: Item, said: &mut Vec<String>) {
        self.words.push((Travel::TAKE, Some(item)));
        said.push(format!("picked up the {}", item_name(item)));
    }

    fn drop_ground(&mut self, k: usize) -> Item {
        self.which.remove(k);
        self.ground.remove(k).0
    }

    /// The index in `ground` of the nearest part within `reach` of `me`: the
    /// first of equals, as the world's own take finds it.
    fn nearest_within(&self, me: V3, reach: Fx) -> Option<usize> {
        self.ground
            .iter()
            .enumerate()
            .map(|(k, (_, at))| (k, flat(*at, me)))
            .filter(|(_, gap)| gap.raw() <= reach.raw())
            .min_by_key(|(_, gap)| gap.raw())
            .map(|(k, _)| k)
    }

    /// The nearest part lying about (not a kill's: the world gives those)
    /// within `reach` of `me`, taken into the bag. What the game's take key
    /// does; the rig walks onto them instead (`walk_over`). A full bag takes
    /// nothing.
    pub fn take_near(&mut self, w: &World, me: V3, reach: Fx) -> Option<Item> {
        if !self.seat(w).has_room() {
            return None;
        }
        // The world takes only from `morph_reach`, whatever is asked here.
        let k = self.nearest_within(me, reach.min(t::morph_reach()))?;
        let item = self.drop_ground(k);
        self.words.push((Travel::TAKE, Some(item)));
        Some(item)
    }
}

/// How far along the floor `a` is from `b`: `V3::flat_len`, right at any
/// distance the map has.
pub fn flat(a: V3, b: V3) -> Fx {
    a.sub(b).flat_len()
}

fn kind_name(k: TrophyKind) -> String {
    format!("{k:?}").to_lowercase()
}

pub fn species_name(s: SpeciesId) -> String {
    species::lookup(s).map_or_else(|| format!("#{}", s.0), |s| s.slug())
}

pub fn item_name(i: Item) -> String {
    match i {
        Item::Egg(s) => format!("{} egg", species_name(s)),
        Item::Trophy(k, s) => format!("{} {}", species_name(s), kind_name(k)),
        Item::Gear(p) => p.name().to_string(),
    }
}

fn low<T: std::fmt::Debug>(x: T) -> String {
    format!("{x:?}").to_lowercase()
}

/// What a feeding changed, in words.
pub fn say(l: &Line) -> String {
    match l {
        Line::Stance(s) => format!("it stands {} now", low(s)),
        Line::Head(h) => format!("its head is {} now", low(h)),
        Line::Tail(x) => format!("its tail is {} now", low(x)),
        Line::Segments => "its body is cut into new segments".to_string(),
        Line::Limb(i, b, r) => format!("pair {i} has become {} ({})", low(b), low(r)),
        Line::NewLimb(i, b) => format!("a new pair {i} has budded ({})", low(b)),
        Line::LostLimb(i) => format!("pair {i} is gone"),
        Line::Tip(i, x) => format!("pair {i} ends in {} now", low(x)),
        Line::Jaw(x) => format!("its jaw is {} now", low(x)),
        Line::Crown(x) => format!("it is crowned with {}", low(x)),
        Line::TailTip(x) => format!("its tail ends in {}", low(x)),
        Line::Hide(x) => format!("its hide is {} now", low(x)),
        Line::Back => "its back has changed".to_string(),
        Line::Flies(true) => "it can fly".to_string(),
        Line::Flies(false) => "it cannot fly now".to_string(),
        Line::Burrows(true) => "it can burrow".to_string(),
        Line::Burrows(false) => "it cannot burrow now".to_string(),
        Line::Size(d) => {
            if d.raw() > 0 {
                "it has grown larger".to_string()
            } else {
                "it has grown smaller".to_string()
            }
        }
    }
}

impl Kept {
    /// Once a frame: the morph at heel, what is underfoot taken up, the blood
    /// the fighter drew, and what the world did to the morph -- said. **None
    /// of this decides anything**: the seconds fought, the edge a meal lent
    /// and the ward on a hit taken were made by `advance` itself
    /// (`sim::morph_seat`); this reads them off the two worlds. `before` is
    /// the world going into the frame, `w` the world it made, and `hp_before`
    /// the fighter's health going in. (The wreck's parts are handed over as words.)
    pub fn tick(&mut self, before: &World, w: &World, hp_before: i32) -> Vec<String> {
        let mut said = Vec::new();
        let me = w.players[0].pos;
        let reach = t::morph_reach();
        // What the world says was taken is gone from the floor.
        let taken = w.morphs[self.seat].taken;
        if taken != 0 {
            let mut k = 0;
            while k < self.which.len() {
                if taken >> self.which[k] & 1 != 0 {
                    self.drop_ground(k);
                } else {
                    k += 1;
                }
            }
        }

        // What is underfoot.
        if self.walk_over {
            while self.seat(w).has_room()
                && let Some(k) = self.nearest_within(me, reach)
            {
                let item = self.drop_ground(k);
                self.pick(item, &mut said);
            }
        }

        // **A kill's part**: laid where the body fell by the sim
        // (`World::mourn`) and picked up by walking into it, like any trophy,
        // and put in the bag by the sim, in the same frame. It is said here.
        if let Some(item @ Item::Trophy(..)) = w.picked[self.seat] {
            said.push(format!("picked up the {}", item_name(item)));
        }

        // The morph out of its cage goes where its mood takes it.
        self.word_of_mood = None;
        if self.free(w) {
            if !self.walker.placed {
                // It comes out of the cage, not to your side.
                let at = self.at;
                self.walker.place(before, at, w.players[self.seat].facing);
            }
            let body = self.body(w);
            let lying = self.ground.iter().map(|(_, at)| *at);
            let dropped = w.loose.iter().flatten().map(|l| l.at);
            self.word_of_mood = self.walker.step(w, self.seat, body, lying.chain(dropped));
            self.at = self.walker.at;
        }

        // The blood drawn this frame, for the count of blows: what the
        // fighter's own blow did to a creature near it, the world's own
        // reading (`MorphSeat::drew`), before any edge was added.
        let drawn = w.morphs[self.seat].drew;
        // **A blow is what fills it, not the damage** (systems morph cut H): a
        // run of frames in which something of ours was struck is one blow,
        // however many it hit.
        if drawn > 0 && !self.struck {
            self.blows += 1;
        }
        self.struck = drawn > 0;
        // The seconds the world counted (`counted` moves once a second).
        let (was, now) = (&before.morphs[self.seat], &w.morphs[self.seat]);
        if was.has && now.has && was.counted != now.counted {
            self.fought += 1;
        }
        // Its hunger, said as it rises: once a step, in the reply to the
        // blow that took it there.
        if self.free(w) {
            let a = self.seat(w).appetite;
            let step = a.step();
            if step > self.told {
                let n = t::morph_steps().max(1);
                said.push(if a.hungry() {
                    format!(
                        "the morph is {}: it will eat now ({step} of {n})",
                        hunger_word(step, n)
                    )
                } else {
                    format!("the morph grows {} ({step} of {n})", hunger_word(step, n))
                });
            }
            self.told = step;
        }

        // The ward on a hit taken: the world turned it; this says so.
        let back = self.seat(w).turned as i32;
        if back > 0 {
            let hp = w.players[self.seat].health;
            said.push(format!(
                "the ward turned {back} of {}",
                hp_before - hp + back
            ));
        }
        if was.lent.is_some() && now.lent.is_none() {
            said.push("what the morph's meal lent you has gone".to_string());
        }
        said
    }
}

/// A hunger step in a word: `0` is just fed, `n` is eating.
pub fn hunger_word(step: i32, n: i32) -> &'static str {
    const WORDS: [&str; 5] = ["sated", "stirring", "restless", "keen", "hungry"];
    WORDS[sim::appetite::band(step, n, WORDS.len() as i32)]
}

impl Kept {
    pub fn bag_text(&self, w: &World) -> String {
        let s = self.seat(w);
        if s.carried() == 0 {
            return "bag: empty".to_string();
        }
        let items: Vec<String> = s
            .items()
            .enumerate()
            .map(|(i, it)| format!("{}) {}", i + 1, item_name(it)))
            .collect();
        format!("bag: {}", items.join("  "))
    }

    /// How grown it is, in whole percent.
    pub fn grown_percent(&self, w: &World) -> i32 {
        ((self.seat(w).morph.growth.raw() as i64 * 100) >> 16) as i32
    }

    /// The stage it has passed, once grown: `(stage, of)`.
    pub fn stage_of(&self, w: &World) -> Option<(u8, i32)> {
        let m = &self.seat(w).morph;
        m.grown()
            .then(|| (m.tier.min(t::morph_stages() as u8), t::morph_stages()))
    }

    /// How big the ball it is drawn as is, across (m): by how grown it is.
    pub fn size(&self, w: &World) -> Fx {
        let m = self.seat(w).morph;
        Fx::ratio(7, 10)
            .add(m.growth.mul(Fx::ratio(7, 10)))
            .add(Fx::ratio(m.tier as i32, 5))
    }

    /// The body its walker walks.
    pub fn body(&self, w: &World) -> walk::Body {
        walk::Body {
            radius: Fx::from_raw(self.size(w).raw() / 2),
            pace: t::heel_amble(),
        }
    }

    /// `morph`: what it is, and how hungry.
    pub fn morph_text(&self, w: &World) -> String {
        if !self.free(w) {
            return "you have no morph with you".to_string();
        }
        let s = self.seat(w);
        let frame = w.frame;
        let caps = sim::breed::plan::assess(&s.morph.genome).caps;
        let more = self
            .stage_of(w)
            .map_or(String::new(), |(s, n)| format!(", stage {s} of {n}"));
        let lean = s.leaning().map_or(String::new(), |(s, n)| {
            format!("; leaning {} ({n} parts eaten)", species_name(s))
        });
        format!(
            "morph: {} {}, {} meals, grown {}%{more}{}{}{lean}; hunger {} of {}; refused {} times; {} blows struck; {} s fought",
            s.morph.stage(),
            if s.morph.of == Morph::UNFORMED {
                "formless".to_string()
            } else {
                species_name(SpeciesId(s.morph.of))
            },
            s.meals,
            self.grown_percent(w),
            if caps.flies { ", flies" } else { "" },
            if caps.burrows { ", burrows" } else { "" },
            s.appetite.step(),
            t::morph_steps().max(1),
            self.refusals,
            self.blows,
            self.fought
        ) + &s
            .lent
            .filter(|l| l.holds(frame))
            .map_or(String::new(), |l| {
                format!("; lent {:?} {}s", l.virtue, l.left(frame) / 60)
            })
    }

    /// Which bag slot a `feed` names: a number, or the words of a name (every
    /// word held by it; an egg only if the words say `egg`, so a part is never
    /// the egg by mistake).
    pub fn which(&self, w: &World, words: &[&str]) -> Result<usize, Declined> {
        let bag: Vec<Item> = self.seat(w).items().collect();
        if let Some(n) = words.first().and_then(|a| a.parse::<usize>().ok()) {
            if n == 0 || n > bag.len() {
                return Err(declined(
                    "no_item",
                    format!("no item {n}"),
                    format!("{}; `bag` lists what you carry", self.bag_text(w)),
                ));
            }
            return Ok(n - 1);
        }
        let want: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
        let eggs = want.iter().any(|w| w == "egg");
        let hits: Vec<usize> = (0..bag.len())
            .filter(|&i| {
                let name = item_name(bag[i]);
                (eggs || !matches!(bag[i], Item::Egg(_)))
                    && want.iter().all(|w| name.contains(w.as_str()))
            })
            .collect();
        let Some(&first) = hits.first() else {
            return Err(declined(
                "no_item",
                format!("nothing in your pack is `{}`", words.join(" ")),
                format!("{}; `feed <n>` or `feed <name>`", self.bag_text(w)),
            ));
        };
        let name = item_name(bag[first]);
        if hits.iter().any(|&i| item_name(bag[i]) != name) {
            return Err(declined(
                "ambiguous",
                format!("`{}` is more than one thing in your pack", words.join(" ")),
                format!("{}; say more of the name", self.bag_text(w)),
            ));
        }
        Ok(first)
    }

    /// `feed <n>` or `feed <name>`; `yes` after an egg's name to let it
    /// restart a morph that has grown.
    pub fn feed(&mut self, w: &World, args: &[&str]) -> Result<String, Declined> {
        let confirmed = args.iter().any(|a| matches!(*a, "yes" | "confirm"));
        let words: Vec<&str> = args
            .iter()
            .copied()
            .filter(|a| !matches!(*a, "yes" | "confirm"))
            .collect();
        if words.is_empty() {
            return Err(declined(
                "usage",
                "feed wants a number or a name",
                format!(
                    "feed <n> or feed <name>, as in `feed talon`; {}",
                    self.bag_text(w)
                ),
            ));
        }
        let i = self.which(w, &words)?;
        self.feed_at(w, i, confirmed)
    }

    /// The slot a key feeds: the first part, and an egg only if that is all
    /// there is.
    pub fn next_to_feed(&self, w: &World) -> Option<usize> {
        let s = self.seat(w);
        s.items()
            .position(|i| !matches!(i, Item::Egg(_)))
            .or_else(|| (s.carried() > 0).then_some(0))
    }

    /// Feed bag slot `i` (a slot that exists): the reply, and the feeding
    /// queued as an input (`word`) -- or the refusal. The world eats it on
    /// the frame that carries the word; what is said is what that frame will
    /// do, worked out by the same rule on a copy of the seat.
    pub fn feed_at(&mut self, w: &World, i: usize, confirmed: bool) -> Result<String, Declined> {
        let me = w.players[self.seat].pos;
        // Something has to be there to eat it.
        if !self.there(w, me) {
            let off = flat(self.home, me).to_f32_for_render();
            let reach = t::morph_reach().to_f32_for_render();
            return Err(declined(
                "nothing_here",
                format!(
                    "there is nothing here to feed: the cage is {off:.0} m off, and feed reaches {reach:.0} m"
                ),
                "walk to the cage (or let the morph out to follow you), then `feed`",
            ));
        }
        let seat = self.seat(w);
        let Some(item) = seat.items().nth(i) else {
            return Err(declined("no_item", format!("no item {}", i + 1), ""));
        };
        if seat.appetite.ask().is_err() {
            self.refusals += 1;
            // The one reason there is: it is not hungry. No part is refused
            // for what it is, and the reply says so.
            let (step, n) = (seat.appetite.step(), t::morph_steps().max(1));
            return Ok(format!(
                "the morph is not hungry yet ({}, hunger {step} of {n}): it turns from the {} and it stays in your pack. It is not the part; it fills as you fight creatures (a second of fighting at a time).\n{}",
                hunger_word(step, n),
                item_name(item),
                self.bag_text(w)
            ));
        }
        // An egg starts a morph over: not by a slip of a number.
        if matches!(item, Item::Egg(_)) && seat.morph.generation > 0 && !confirmed {
            return Err(declined(
                "restarts_it",
                format!(
                    "the {} would start your morph over (now {} {}, {} meals)",
                    item_name(item),
                    seat.morph.stage(),
                    self.kind(w),
                    seat.meals
                ),
                format!("`feed {} yes` if you mean it; {}", i + 1, self.bag_text(w)),
            ));
        }
        // The world's own rule, on a copy: what the frame that carries the
        // word will do.
        let was_free = self.free(w);
        let mut ghost = seat;
        let Some(meal) = ghost.eat_slot(i, w.frame.wrapping_add(1)) else {
            return Err(declined("no_item", format!("no item {}", i + 1), ""));
        };
        self.words.push((Travel::feed(item), None));
        self.told = 0;
        let mut out = format!("the morph eats the {}.", item_name(item));
        if !was_free {
            out.push_str(" The bars give way; it comes out after you.");
        }
        match item {
            Item::Egg(s) => {
                out.push_str(&format!(" It starts over as a young {}.", species_name(s)));
            }
            Item::Trophy(..) => {
                let lines: Vec<String> = meal.feeding.iter().map(say).collect();
                if !lines.is_empty() {
                    out.push_str(&format!(" {}.", capital(&lines.join("; "))));
                }
                if meal.passed {
                    out.push_str(&format!(
                        " It has passed a stage: now {} ({} of {}).",
                        ghost.morph.stage(),
                        ghost.morph.tier,
                        t::morph_stages()
                    ));
                } else if meal.was_grown && lines.is_empty() {
                    out.push_str(" It is as grown as it will get; the meal only lends its virtue.");
                }
                let s = match item {
                    Item::Trophy(_, s) => s,
                    _ => meal.from,
                };
                if meal.was_grown && meal.from != s {
                    out.push_str(&format!(
                        " It leans toward the {}, which it has eaten most.",
                        species_name(meal.from)
                    ));
                }
                if !meal.own {
                    out.push_str(&format!(
                        " (The {} has no body of its own yet: eaten as {}.)",
                        species_name(meal.from),
                        species_name(stood_in_by(meal.from))
                    ));
                }
                out.push_str(match meal.virtue {
                    Some(Virtue::Ward) => " Something hard settles over you.",
                    _ => " Your hands feel sharper.",
                });
            }
            // The Novice's wreck is taken with `take`, never fed.
            Item::Gear(_) => {}
        }
        out.push('\n');
        // What is left: the bag after the meal.
        out.push_str(&bag_of(&ghost));
        Ok(out)
    }
}

/// A bag as the line that tells it.
fn bag_of(s: &MorphSeat) -> String {
    if s.carried() == 0 {
        return "bag: empty".to_string();
    }
    let items: Vec<String> = s
        .items()
        .enumerate()
        .map(|(i, it)| format!("{}) {}", i + 1, item_name(it)))
        .collect();
    format!("bag: {}", items.join("  "))
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}
