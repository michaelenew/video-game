//! **The morph in the wreck, as one thing the rig and the game both keep**
//! (systems morph cut N; it was `play/src/morph.rs` until the game wanted it,
//! cuts H, M, Y, Z in `docs/world/systems/`).
//!
//! What it holds is [`Kept`]: the cage, the parts lying round it, the bag, the
//! morph, how hungry it is ([`crate::appetite`]), how long the fighter has
//! fought, what it has eaten. What it decides is the words and the counting:
//! which seconds are fighting seconds, what a meal does and says, a part
//! taken, a feeding refused. The rig (`play`, `start underfall morph`) and the
//! game (`--morph`, `game::tended`) call these and add only their own faces.
//!
//! **None of it is in the `World`, and one part of it reaches the fight:**
//! [`Kept::tick`] applies the *lent* virtue to the world after a frame -- an
//! Edge adds a share to the creature's lost health, a Ward gives back a share
//! of the hit -- so the world it leaves is not the one `advance` made. In a
//! single-player run nothing replays the frame, so this is harmless there; a
//! rollback, or a second machine, would see the world without it. What it
//! would take to move into the snapshot is in
//! `docs/world/systems/morph-n.md` (a [`crate::appetite::Lent`] is a virtue
//! and a frame: 8 bytes a seat). Everything else here -- hunger, meals, the
//! tier, the eaten tally, the morph's genome -- decides only what the player
//! is told and what is drawn, never an outcome.
//!
//! Fixed point only, and the words are `String`s: this is run once a frame
//! on a handful of integers and allocates only when a thing is said.

use crate::appetite::{Appetite, Lent, Virtue};
use crate::breed::archetypes;
use crate::breed::cross::TrophyKind;
use crate::breed::morph::{Line, Morph};
use crate::fixed::Fx;
use crate::keep::Item;
use crate::math::V3;
use crate::species::{self, SpeciesId};
use crate::tuning as t;

/// What the wreck holds, in whole map metres (x, z) round the Underfall's
/// hulk (`crate::underfall::wreck::HULK`), on its open south side where the
/// salvage pieces are not: the cage with the morph, an egg beside it, and
/// parts that stand in for what creatures will drop. Three of them are the
/// same easy part on purpose: they are what a spammer would feed.
pub const CRATE: (i32, i32) = (-36, 83);
pub const WRECK: [(Item, i32, i32); 6] = [
    (Item::Egg(SpeciesId::HORNBACK), -39, 83),
    (Item::Trophy(TrophyKind::Tooth, SpeciesId::GNAWERS), -33, 84),
    (Item::Trophy(TrophyKind::Tooth, SpeciesId::GNAWERS), -34, 82),
    (Item::Trophy(TrophyKind::Tooth, SpeciesId::GNAWERS), -42, 83),
    (
        Item::Trophy(TrophyKind::Feather, SpeciesId::GALEWING),
        -41,
        80,
    ),
    (Item::Trophy(TrophyKind::Horn, SpeciesId::HORNBACK), -35, 78),
];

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

/// What a morph session holds.
pub struct Kept {
    pub appetite: Appetite,
    /// The hunger step last told to the player, so each rise is said once.
    pub told: i32,
    /// What the last meal lends.
    pub lent: Option<Lent>,
    pub morph: Morph,
    pub bag: Vec<Item>,
    pub ground: Vec<(Item, V3)>,
    /// The cage.
    pub home: V3,
    /// Out of the cage, and at heel.
    pub free: bool,
    pub at: V3,
    pub meals: u32,
    pub refusals: u32,
    /// Blows landed on creatures since it woke (told by `morph`, for pacing).
    pub blows: u32,
    /// Whether last frame drew blood (a blow still landing).
    pub struck: bool,
    /// Seconds in which damage of the fighter's landed, since it woke.
    pub fought: u32,
    /// The second (`frame / 60`) last counted, so a second counts once.
    pub counted: Option<u32>,
    /// Parts eaten, by species: what it is turning into is what it has
    /// eaten most of (a game's own, like the bag; none of it is in the `World`).
    pub eaten: Vec<(SpeciesId, u32)>,
    /// Whether a part is picked up by walking onto it (the rig), or only
    /// when asked for ([`Kept::take_near`], the game's key).
    pub walk_over: bool,
}

impl Kept {
    pub fn wake(w: &crate::World, walk_over: bool) -> Kept {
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
        let base = archetypes::of_species(SpeciesId::GNAWERS)
            .copied()
            .unwrap_or(archetypes::RIDGEBACK);
        let home = place(CRATE.0, CRATE.1);
        Kept {
            appetite: Appetite::new(),
            told: 0,
            lent: None,
            morph: Morph::hatch(&base, 0),
            bag: Vec::new(),
            ground: WRECK
                .iter()
                .map(|&(i, dx, dz)| (i, place(dx, dz)))
                .collect(),
            home,
            free: false,
            at: home,
            meals: 0,
            refusals: 0,
            blows: 0,
            struck: false,
            fought: 0,
            counted: None,
            eaten: Vec::new(),
            walk_over,
        }
    }

    /// The help-text tag.
    pub fn tag(&self) -> char {
        'z'
    }

    /// What it has eaten most of (the earlier on a tie), if it has eaten.
    pub fn leaning(&self) -> Option<(SpeciesId, u32)> {
        let mut best: Option<(SpeciesId, u32)> = None;
        for &(s, n) in &self.eaten {
            if best.is_none_or(|(_, b)| n > b) {
                best = Some((s, n));
            }
        }
        best
    }

    fn tally(&mut self, s: SpeciesId) {
        match self.eaten.iter_mut().find(|(x, _)| *x == s) {
            Some((_, n)) => *n += 1,
            None => self.eaten.push((s, 1)),
        }
    }

    /// What it is, by name: its egg's creature, or what it leans toward.
    pub fn kind(&self) -> String {
        if self.morph.of != Morph::UNFORMED {
            species_name(SpeciesId(self.morph.of))
        } else if let Some((s, _)) = self.leaning() {
            format!("thing leaning {}", species_name(s))
        } else {
            "formless thing".to_string()
        }
    }

    /// Whether the cage, or the morph at heel, is within reach of `me`.
    pub fn there(&self, me: V3) -> bool {
        self.free || flat(self.home, me).raw() <= t::morph_reach().raw()
    }

    /// `p` is a part taken up from the floor: into the bag, and said.
    fn pick(&mut self, item: Item, said: &mut Vec<String>) {
        said.push(format!("picked up the {}", item_name(item)));
        self.bag.push(item);
    }

    /// The nearest part lying about (not a kill's: the world gives those)
    /// within `reach` of `me`, taken into the bag. What the game's take key
    /// does; the rig walks onto them instead (`walk_over`).
    pub fn take_near(&mut self, me: V3, reach: Fx) -> Option<Item> {
        let (k, _) = self
            .ground
            .iter()
            .enumerate()
            .map(|(k, (_, at))| (k, flat(*at, me)))
            .filter(|(_, gap)| gap.raw() <= reach.raw())
            .min_by_key(|(_, gap)| gap.raw())?;
        let (item, _) = self.ground.remove(k);
        self.bag.push(item);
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

/// **STOPGAP, the creature lead's to replace.** A species with no genome
/// (`archetypes::of_species` is `None`: the lakestilts, the brackenmaw) is
/// eaten as the nearest creature that has one, by what it is: a long-legged
/// wader is a galewing's kin, a clawed beast a mantis's. When a species is
/// given its own genome this table has no row for it, and its parts are its
/// own. Anything not listed here is eaten as the gnawers it hatched from.
pub const STAND_IN: [(SpeciesId, SpeciesId); 2] = [
    (SpeciesId::LAKESTILTS, SpeciesId::GALEWING),
    (SpeciesId::BRACKENMAW, SpeciesId::MANTIS),
];

/// The species whose genome stands in for `s`'s.
fn stood_in_by(s: SpeciesId) -> SpeciesId {
    STAND_IN
        .iter()
        .find(|(from, _)| *from == s)
        .map_or(SpeciesId::GNAWERS, |(_, to)| *to)
}

/// The genome a species' parts are eaten as, and whether it is its own.
fn donor_genome(s: SpeciesId) -> (&'static crate::breed::Genome, bool) {
    if let Some(g) = archetypes::of_species(s) {
        return (g, true);
    }
    (
        archetypes::of_species(stood_in_by(s)).unwrap_or(&archetypes::GNAWER),
        false,
    )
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

/// Is anything of the fighter's (seat 0) at work in the world other than a
/// blow in hand: an effect, a bolt, a gust, a shard, a patch of her ground,
/// or a creature bleeding from her? What lets a caster's damage, which lands
/// long after and far from the cast, be hers.
fn owns(w: &crate::World) -> bool {
    w.effects.iter().flatten().any(|e| e.owner == 0)
        || w.bolts.iter().flatten().any(|b| b.owner == 0)
        || w.gusts.iter().flatten().any(|g| g.owner == 0)
        || w.debris.iter().flatten().any(|d| d.owner == 0)
        || w.ground.iter().any(|g| g.live() && g.owner == 0)
        || w.monsters
            .iter()
            .flatten()
            .any(|b| b.bleeding > 0 && b.bled_by == 0)
}

impl Kept {
    /// Once a frame: the morph at heel, what is underfoot taken up, the blood
    /// the fighter drew and the ward or edge a meal lent (applied round
    /// `advance`, as `loot_a` does armour). `before` is the world going into
    /// the frame, `w` the world it made, and `hp_before` the fighter's health
    /// going in.
    pub fn tick(
        &mut self,
        before: &crate::World,
        w: &mut crate::World,
        hp_before: i32,
    ) -> Vec<String> {
        let mut said = Vec::new();
        let frame = w.frame;
        let me = w.players[0].pos;
        let reach = t::morph_reach();
        let near = |a: V3| flat(a, me).raw() <= reach.raw();

        // What is underfoot.
        if self.walk_over {
            let mut k = 0;
            while k < self.ground.len() {
                if near(self.ground[k].1) {
                    let (item, _) = self.ground.remove(k);
                    self.pick(item, &mut said);
                } else {
                    k += 1;
                }
            }
        }

        // **A kill's part**: laid where the body fell by the sim
        // (`World::mourn`) and picked up by walking into it, like any trophy;
        // the sim says so in `picked`, and it goes into the same bag. The one
        // rule is the sim's, so this only listens.
        if let Some(item @ Item::Trophy(..)) = w.picked[0] {
            self.pick(item, &mut said);
        }

        // The morph at heel keeps its distance.
        if self.free {
            let to = V3::new(me.x.sub(self.at.x), Fx::ZERO, me.z.sub(self.at.z));
            let gap = to.len();
            let keep = t::morph_follow();
            if gap.raw() > keep.raw() {
                let step = gap.sub(keep).min(Fx::ratio(1, 5));
                let at = self.at.add(to.scale(step.div(gap)));
                let y = w
                    .terrain()
                    .ground_under(V3::new(at.x, me.y.add(Fx::from_int(4)), at.z));
                self.at = V3::new(at.x, y, at.z);
            }
        }

        // The blood drawn this frame (Y's clock), and the edge on it. Only
        // what the fighter's own blow did: a creature hurting another is not
        // blood on their hands, so a hit counts while a blow is active and
        // the creature is near.
        let blow =
            |w: &crate::World| matches!(w.players[0].action, crate::state::Action::Active { .. });
        let mine = blow(before) || blow(w);
        let close = t::morph_sense();
        let mut drawn = 0;
        let edge = self.lent;
        for (i, was) in before.monsters.iter().enumerate() {
            if let (Some(was), Some(now)) = (was, w.monsters[i].as_mut())
                && mine
                && now.health < was.health
                && flat(now.pos, me).raw() <= close.raw()
            {
                let lost = was.health - now.health;
                drawn += lost;
                if let Some(l) = edge {
                    now.health = (now.health - l.extra(frame, lost)).max(1);
                }
            }
        }
        for (i, was) in before.critters.all.iter().enumerate() {
            let now = &mut w.critters.all[i];
            if mine
                && now.health < was.health
                && was.health > 0
                && flat(now.pos, me).raw() <= close.raw()
            {
                let lost = (was.health - now.health) as i32;
                drawn += lost;
                if let Some(l) = edge {
                    let more = l.extra(frame, lost);
                    now.health = (now.health as i32 - more).max(1) as i16;
                }
            }
        }
        // **A blow is what fills it, not the damage** (systems morph cut H):
        // damage ran 30 times as fast on a crowd as on a lone creature (a
        // sweep through a herd was nine hundred in six seconds), so a
        // meal every ten seconds of fighting. A run of frames in which
        // something of ours was struck is one blow, however many it hit.
        if drawn > 0 && !self.struck {
            self.blows += 1;
        }
        self.struck = drawn > 0;
        // **Fighting time is what fills it** (systems morph cut M): a blow
        // count starved the caster (a Cataclysm, a pillar's burn, a bolt are
        // a handful of "blows" for most of a minute of fighting). A second
        // counts if any creature lost health in it while something of the
        // fighter's own was at work: a blow of hers (as above), or anything
        // she owns in the world -- an effect, a bolt, a gust, a shard, a
        // patch of her ground -- or a bleed she opened. One count a second
        // however many creatures or hits.
        let lost = before
            .monsters
            .iter()
            .zip(w.monsters.iter())
            .any(|(a, b)| matches!((a, b), (Some(a), Some(b)) if b.health < a.health))
            || before
                .critters
                .all
                .iter()
                .zip(w.critters.all.iter())
                .any(|(a, b)| b.health < a.health && a.health > 0);
        let hers = drawn > 0 || (lost && (owns(before) || owns(w)));
        if hers {
            let second = frame / 60;
            if self.counted != Some(second) {
                self.counted = Some(second);
                self.appetite.fought_for(1);
                self.fought += 1;
            }
        }
        // Its hunger, said as it rises: once a step, in the reply to the
        // blow that took it there.
        if self.free {
            let step = self.appetite.step();
            if step > self.told {
                let n = t::morph_steps().max(1);
                said.push(if self.appetite.hungry() {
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

        // The ward on a hit taken.
        let hp = w.players[0].health;
        if let Some(l) = self.lent
            && hp > 0
            && hp < hp_before
        {
            let back = l.turned(frame, hp_before - hp);
            if back > 0 {
                let full = w.players[0].full_health();
                w.players[0].health = (hp + back).min(full);
                said.push(format!("the ward turned {back} of {}", hp_before - hp));
            }
        }
        if let Some(l) = self.lent
            && !l.holds(frame)
        {
            self.lent = None;
            said.push("what the morph's meal lent you has gone".to_string());
        }
        said
    }
}

/// A hunger step in a word: `0` is just fed, `n` is eating.
pub fn hunger_word(step: i32, n: i32) -> &'static str {
    const WORDS: [&str; 5] = ["sated", "stirring", "restless", "keen", "hungry"];
    WORDS[(step.clamp(0, n) * 4 / n.max(1)) as usize]
}

impl Kept {
    pub fn bag_text(&self) -> String {
        if self.bag.is_empty() {
            return "bag: empty".to_string();
        }
        let items: Vec<String> = self
            .bag
            .iter()
            .enumerate()
            .map(|(i, it)| format!("{}) {}", i + 1, item_name(*it)))
            .collect();
        format!("bag: {}", items.join("  "))
    }

    /// How grown it is, in whole percent.
    pub fn grown_percent(&self) -> i32 {
        ((self.morph.growth.raw() as i64 * 100) >> 16) as i32
    }

    /// The stage it has passed, once grown: `(stage, of)`.
    pub fn stage_of(&self) -> Option<(u8, i32)> {
        self.morph.grown().then(|| {
            (
                self.morph.tier.min(t::morph_stages() as u8),
                t::morph_stages(),
            )
        })
    }

    /// `morph`: what it is, and how hungry.
    pub fn morph_text(&self, frame: u32) -> String {
        if !self.free {
            return "you have no morph with you".to_string();
        }
        let caps = crate::breed::plan::assess(&self.morph.genome).caps;
        let more = self
            .stage_of()
            .map_or(String::new(), |(s, n)| format!(", stage {s} of {n}"));
        let lean = self.leaning().map_or(String::new(), |(s, n)| {
            format!("; leaning {} ({n} parts eaten)", species_name(s))
        });
        format!(
            "morph: {} {}, {} meals, grown {}%{more}{}{}{lean}; hunger {} of {}; refused {} times; {} blows struck; {} s fought",
            self.morph.stage(),
            if self.morph.of == Morph::UNFORMED {
                "formless".to_string()
            } else {
                species_name(SpeciesId(self.morph.of))
            },
            self.meals,
            self.grown_percent(),
            if caps.flies { ", flies" } else { "" },
            if caps.burrows { ", burrows" } else { "" },
            self.appetite.step(),
            t::morph_steps().max(1),
            self.refusals,
            self.blows,
            self.fought
        ) + &self
            .lent
            .filter(|l| l.holds(frame))
            .map_or(String::new(), |l| {
                format!("; lent {:?} {}s", l.virtue, l.left(frame) / 60)
            })
    }

    /// Which bag slot a `feed` names: a number, or the words of a name (every
    /// word held by it; an egg only if the words say `egg`, so a part is never
    /// the egg by mistake).
    pub fn which(&self, words: &[&str]) -> Result<usize, Declined> {
        if let Some(n) = words.first().and_then(|a| a.parse::<usize>().ok()) {
            if n == 0 || n > self.bag.len() {
                return Err(declined(
                    "no_item",
                    format!("no item {n}"),
                    format!("{}; `bag` lists what you carry", self.bag_text()),
                ));
            }
            return Ok(n - 1);
        }
        let want: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
        let eggs = want.iter().any(|w| w == "egg");
        let hits: Vec<usize> = (0..self.bag.len())
            .filter(|&i| {
                let name = item_name(self.bag[i]);
                (eggs || !matches!(self.bag[i], Item::Egg(_)))
                    && want.iter().all(|w| name.contains(w.as_str()))
            })
            .collect();
        let Some(&first) = hits.first() else {
            return Err(declined(
                "no_item",
                format!("nothing in your pack is `{}`", words.join(" ")),
                format!("{}; `feed <n>` or `feed <name>`", self.bag_text()),
            ));
        };
        let name = item_name(self.bag[first]);
        if hits.iter().any(|&i| item_name(self.bag[i]) != name) {
            return Err(declined(
                "ambiguous",
                format!("`{}` is more than one thing in your pack", words.join(" ")),
                format!("{}; say more of the name", self.bag_text()),
            ));
        }
        Ok(first)
    }

    /// `feed <n>` or `feed <name>`; `yes` after an egg's name to let it
    /// restart a morph that has grown.
    pub fn feed(&mut self, frame: u32, me: V3, args: &[&str]) -> Result<String, Declined> {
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
                    self.bag_text()
                ),
            ));
        }
        let i = self.which(&words)?;
        self.feed_at(i, frame, me, confirmed)
    }

    /// The slot a key feeds: the first part, and an egg only if that is all
    /// there is.
    pub fn next_to_feed(&self) -> Option<usize> {
        self.bag
            .iter()
            .position(|i| !matches!(i, Item::Egg(_)))
            .or_else(|| (!self.bag.is_empty()).then_some(0))
    }

    /// Feed bag slot `i` (a slot that exists): eaten, or the refusal.
    pub fn feed_at(
        &mut self,
        i: usize,
        frame: u32,
        me: V3,
        confirmed: bool,
    ) -> Result<String, Declined> {
        // Something has to be there to eat it.
        if !self.there(me) {
            return Err(declined(
                "nothing_here",
                "there is nothing here to feed",
                "",
            ));
        }
        let item = self.bag[i];
        if self.appetite.ask().is_err() {
            self.refusals += 1;
            // The one reason there is: it is not hungry. No part is refused
            // for what it is, and the reply says so.
            let (step, n) = (self.appetite.step(), t::morph_steps().max(1));
            return Ok(format!(
                "the morph is not hungry yet ({}, hunger {step} of {n}): it turns from the {} and it stays in your pack. It is not the part; it fills as you fight creatures (a second of fighting at a time).\n{}",
                hunger_word(step, n),
                item_name(item),
                self.bag_text()
            ));
        }
        // An egg starts a morph over: not by a slip of a number.
        if matches!(item, Item::Egg(_)) && self.morph.generation > 0 && !confirmed {
            return Err(declined(
                "restarts_it",
                format!(
                    "the {} would start your morph over (now {} {}, {} meals)",
                    item_name(item),
                    self.morph.stage(),
                    self.kind(),
                    self.meals
                ),
                format!("`feed {} yes` if you mean it; {}", i + 1, self.bag_text()),
            ));
        }
        self.bag.remove(i);
        self.appetite.ate();
        self.told = 0;
        self.meals += 1;
        let mut out = format!("the morph eats the {}.", item_name(item));
        if !self.free {
            self.free = true;
            out.push_str(" The bars give way; it comes out after you.");
        }
        match item {
            Item::Egg(s) => {
                if let Some(g) = archetypes::of_species(s) {
                    self.morph.eat_egg(g, s.0);
                }
                self.eaten.clear();
                out.push_str(&format!(" It starts over as a young {}.", species_name(s)));
            }
            Item::Trophy(k, s) => {
                self.tally(s);
                // A grown morph is pulled toward what it has eaten most, not
                // only toward this part's creature: that is what it is turning
                // into. A young one takes each part as it comes.
                let grown = self.morph.grown();
                let lean = self.leaning().map_or(s, |(l, _)| l);
                let from = if grown { lean } else { s };
                let (g, own) = donor_genome(from);
                let tier = self.morph.tier;
                let f = self.morph.eat(k, g);
                let lines: Vec<String> = f.iter().map(say).collect();
                if !lines.is_empty() {
                    out.push_str(&format!(" {}.", capital(&lines.join("; "))));
                }
                if self.morph.tier > tier {
                    out.push_str(&format!(
                        " It has passed a stage: now {} ({} of {}).",
                        self.morph.stage(),
                        self.morph.tier,
                        t::morph_stages()
                    ));
                } else if grown && lines.is_empty() {
                    out.push_str(" It is as grown as it will get; the meal only lends its virtue.");
                }
                if grown && from != s {
                    out.push_str(&format!(
                        " It leans toward the {}, which it has eaten most.",
                        species_name(from)
                    ));
                }
                if !own {
                    out.push_str(&format!(
                        " (The {} has no body of its own yet: eaten as {}.)",
                        species_name(from),
                        species_name(stood_in_by(from))
                    ));
                }
                let l = Lent::of(k, frame);
                self.lent = Some(l);
                out.push_str(match l.virtue {
                    Virtue::Ward => " Something hard settles over you.",
                    Virtue::Edge => " Your hands feel sharper.",
                });
            }
            // The Novice's wreck is taken with `take`, never fed.
            Item::Gear(_) => {}
        }
        out.push('\n');
        out.push_str(&self.bag_text());
        Ok(out)
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}
