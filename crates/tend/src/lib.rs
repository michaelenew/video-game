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
pub use sim::morph_seat::{bulk_of, donor_genome};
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
    /// Story starts with a creature waiting at the hulk. Only reaching
    /// out sends a word. Standalone morph trials still start at heel.
    pub fn waiting(w: &World, walk_over: bool) -> Self {
        let mut k = Self::wake(w, walk_over);
        k.words.clear();
        if let Some(at) = w.waiting_morph(0) {
            k.home = at;
            k.at = at;
        }
        k
    }

    /// **Wake the morph in seat 0**: a young gnawer, at heel, and the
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

    /// A companion already present in a saved hunt. Do not send a wake
    /// word (which replaces its body), or bring the wreck's loot along.
    pub fn at_camp(w: &World) -> Kept {
        let mut kept = Self::wake(w, false);
        kept.arrive_at_camp(w);
        kept
    }

    fn arrive_at_camp(&mut self, w: &World) {
        self.ground.clear();
        self.which.clear();
        self.words.clear();
        self.home = w.players[self.seat].pos;
        self.at = self.home;
        self.walker = walk::Walker::default();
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

    /// At heel: from the first second it is woken (2026-12-28: no cage, it
    /// follows its player; every part it is fed changes it).
    pub fn free(&self, w: &World) -> bool {
        self.seat(w).has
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

    /// What it is, by name: its creature, or what it leans toward.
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

    /// Out, hiding, and further from `me` than a feeding reaches: how far
    /// off it is (m).
    pub fn hiding_from(&self, w: &World, me: V3) -> Option<f32> {
        let gap = flat(self.at, me);
        let reach = t::morph_reach().add(self.body(w).radius);
        (self.free(w) && self.walker.placed && self.walker.low() && gap.raw() > reach.raw())
            .then(|| gap.to_f32_for_render())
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
        if !self.free(w) || !self.seat(w).has_room() {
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
        Item::Egg(s) => format!("{} part", species_name(s)),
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

/// The verb for taking in a part of this kind.
fn verb(k: TrophyKind) -> &'static str {
    use TrophyKind as K;
    match k {
        K::Tooth | K::Fang | K::Quill => "gnaws down",
        K::Claw | K::Talon | K::Horn | K::Beak | K::Hoof | K::Plate | K::Shell => "cracks",
        K::Feather | K::Pelt | K::Chitin | K::TailTip | K::Sac => "swallows",
    }
}

/// Whether a part of this kind puts claws on its forelimbs.
pub fn claws(k: TrophyKind) -> bool {
    matches!(k, TrophyKind::Claw | TrophyKind::Talon)
}

/// [`say`], with a pair of limbs named for where it is on the body.
fn say_plainly(l: &Line) -> String {
    let pair = |i: usize| ["forelimbs", "middle legs", "rear legs", "hind legs"][i.min(3)];
    match l {
        Line::Limb(i, ..) => format!("its {} are remade", pair(*i)),
        Line::NewLimb(i, _) => format!("new {} bud", pair(*i)),
        Line::LostLimb(i) => format!("its {} go", pair(*i)),
        Line::Tip(i, x) => format!("its {} end in {} now", pair(*i), low(x)),
        other => say(other),
    }
}

/// **One plain line of a meal**: what it took in, what its body did, and what
/// you got. `lent` is the virtue and the seconds it holds, none where the
/// meal lends nothing. `formless` is never true for a morph that is woken
/// (it wakes as a young gnawer); it stays for the old callers.
pub fn meal_line(
    item: Item,
    feeding: &[Line],
    passed: bool,
    formless: bool,
    lent: Option<(Virtue, u32)>,
) -> String {
    let (kind, of) = match item {
        Item::Trophy(k, s) => (k, species_name(s)),
        Item::Egg(_) => return "The morph will not eat that.".to_string(),
        Item::Gear(p) => return format!("The morph will not eat the {}.", p.name()),
    };
    let mut body = if claws(kind) && !formless {
        format!("it swells and its forelimbs harden to {of} hooks")
    } else if claws(kind) {
        format!("it swells and grows {of} claws")
    } else {
        format!("it swells and a {of} knob pushes up on its back")
    };
    // What else of its body moved, two at most: the size is said already.
    if !formless {
        // The forelimbs are said already, when claws went on them.
        let said = |l: &&Line| {
            !matches!(l, Line::Size(_))
                && !(claws(kind) && matches!(l, Line::Limb(0, ..) | Line::Tip(0, _)))
        };
        for l in feeding.iter().filter(said).take(2) {
            body.push_str(", ");
            body.push_str(&say_plainly(l));
        }
    }
    if passed {
        body.push_str(", and it passes a stage");
    }
    let mut out = format!(
        "The morph {} the {of} {}: {body}",
        verb(kind),
        kind_name(kind)
    );
    if let Some((v, secs)) = lent {
        out.push_str(&match v {
            Virtue::Edge => format!("; your blows cut deeper for {secs} s"),
            Virtue::Ward => format!("; blows cost you less for {secs} s"),
        });
    }
    out.push('.');
    out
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
        // The player crossed maps. Keep the companion's actual body and bag
        // in the world, but leave the wreck behind and start walking here.
        let arrived = before.arena != w.arena && w.harrow_hunt_laid();
        if arrived {
            self.arrive_at_camp(w);
        }
        let me = w.players[0].pos;
        let reach = t::morph_reach();
        if let Some(at) = w.waiting_morph(self.seat) {
            self.home = at;
            self.at = at;
        }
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
        if self.walk_over && self.free(w) {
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
                // It starts beside its player, a little behind.
                let me = w.players[self.seat];
                let back = V3::new(me.facing.x, Fx::ZERO, me.facing.z).normalized();
                let offered = before.can_befriend(self.seat)
                    && w.morphs[self.seat].morph.of == Morph::UNFORMED;
                let at = if offered {
                    self.home
                } else {
                    me.pos.sub(back.scale(Fx::from_int(2)))
                };
                self.at = at;
                self.walker
                    .place(if arrived { w } else { before }, at, me.facing);
                if offered {
                    self.walker.greet();
                }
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
            // Hunger numbers are for the separate feeding exercise. In
            // Story the companion watches the pack and asks at close range.
            if step > self.told && !w.progression_class(self.seat) {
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
            // Half across, swelled by what it has eaten as it is drawn
            // (`game::tended`).
            radius: Fx::from_raw(
                self.size(w)
                    .mul(Fx::ONE.add(self.seat(w).morph.swell().mul(Fx::from_int(6))))
                    .raw()
                    / 2,
            ),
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
            "morph: {} {}, {} meals, grown {}%{more}{}{}{lean}; hunger {} of {}; refused {} times; hunter combat; {} blows struck; {} s fought",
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
    /// word held by it).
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
        let hits: Vec<usize> = (0..bag.len())
            .filter(|&i| {
                let name = item_name(bag[i]);
                want.iter().all(|w| name.contains(w.as_str()))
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

    /// `feed <n>` or `feed <name>`.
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

    /// The slot a key feeds: the first part.
    pub fn next_to_feed(&self, w: &World) -> Option<usize> {
        (self.seat(w).carried() > 0).then_some(0)
    }

    /// Feed bag slot `i` (a slot that exists): the reply, and the feeding
    /// queued as an input (`word`) -- or the refusal. The world eats it on
    /// the frame that carries the word; what is said is what that frame will
    /// do, worked out by the same rule on a copy of the seat.
    pub fn feed_at(&mut self, w: &World, i: usize, _confirmed: bool) -> Result<String, Declined> {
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
        // **Hiding or not, a morph at heel is fed** (2026-12-28: "the morph is
        // hiding, 4 m off, feed reaches 4 m" refused a feeding for being 1 m
        // short): it is on a leash of `HeelCover` (`walk`), always near, and the
        // meal is the world's, wherever it stands.
        let seat = self.seat(w);
        let Some(item) = seat.items().nth(i) else {
            return Err(declined("no_item", format!("no item {}", i + 1), ""));
        };
        if seat.appetite.ask().is_err() {
            self.refusals += 1;
            // The one reason there is: it is not hungry. No part is refused
            // for what it is, and the reply says so.
            let (step, n) = (seat.appetite.step(), t::morph_steps().max(1));
            let left = (t::morph_fight() - seat.appetite.fought).max(0);
            return Ok(format!(
                "the morph turns its head from the {}: it is not hungry yet ({}, hunger {step} of {n}). It will eat after {left} more seconds of fighting creatures; the part stays in your pack.\n{}",
                item_name(item),
                hunger_word(step, n),
                self.bag_text(w)
            ));
        }
        // The world's own rule, on a copy: what the frame that carries the
        // word will do.
        let mut ghost = seat;
        let Some(meal) = ghost.eat_slot(i, w.frame.wrapping_add(1)) else {
            return Err(declined("no_item", format!("no item {}", i + 1), ""));
        };
        self.words.push((Travel::feed(item), None));
        self.told = 0;
        let lines: Vec<Line> = meal.feeding.iter().copied().collect();
        let mut out = meal_line(
            item,
            &lines,
            meal.passed,
            ghost.morph.of == Morph::UNFORMED,
            meal.virtue
                .map(|v| (v, (t::morph_virtue().max(0) / 60) as u32)),
        );
        if let Item::Trophy(_, s) = item
            && meal.was_grown
            && meal.from != s
        {
            out.push_str(&format!(
                " It leans toward the {}, which it has eaten most.",
                species_name(meal.from)
            ));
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
