//! **The morph in the wreck, as the rig sees it** (systems morph cut Z,
//! `docs/world/systems/morph-z.md`): `start underfall morph` (`morph-y` is
//! the same thing under its old name).
//!
//! The rules of *when it eats* and *what a meal lends* are `sim::appetite`;
//! the morph and its feeding are `sim::breed::morph`. This is the part that
//! is the player's own game's, as `game::bag` is: what lies in the wreck, the
//! bag, the morph at heel, and the words for all of it. None of it is in the
//! `World`. The wreck is a table here (the Underfall's own coordinates, the
//! Lip, behind the spawn); the place would have to hold it.

use sim::appetite::{Appetite, Lent, Virtue};
use sim::breed::archetypes;
use sim::breed::cross::TrophyKind;
use sim::breed::morph::{Line, Morph};
use sim::fixed::Fx;
use sim::keep::Item;
use sim::math::V3;
use sim::species::{self, SpeciesId};
use sim::tuning as t;

use crate::{Session, bearing_text, err, flat_gap, m};

/// What the wreck holds, in whole map metres (x, z) round the Underfall's
/// hulk (`sim::underfall::wreck::HULK`), on its open south side where the
/// salvage pieces are not: the cage with the morph, an egg beside it, and
/// parts that stand in for what creatures will drop. Three of them are the
/// same easy part on purpose: they are what a spammer would feed.
const CRATE: (i32, i32) = (-36, 83);
const WRECK: [(Item, i32, i32); 6] = [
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

/// What a morph session holds.
pub(crate) struct Play {
    appetite: Appetite,
    /// The hunger step last told to the player, so each rise is said once.
    told: i32,
    /// What the last meal lends.
    lent: Option<Lent>,
    morph: Morph,
    bag: Vec<Item>,
    ground: Vec<(Item, V3)>,
    /// The cage.
    home: V3,
    /// Out of the cage, and at heel.
    free: bool,
    at: V3,
    meals: u32,
    refusals: u32,
    /// Blows landed on creatures since it woke (told by `morph`, for pacing).
    blows: u32,
    /// Whether last frame drew blood (a blow still landing).
    struck: bool,
    /// Seconds in which damage of the fighter's landed, since it woke.
    fought: u32,
    /// The second (`frame / 60`) last counted, so a second counts once.
    counted: Option<u32>,
    /// Parts eaten, by species: what it is turning into is what it has
    /// eaten most of (a game's own, like the bag; none of it is in the `World`).
    eaten: Vec<(SpeciesId, u32)>,
}

impl Play {
    pub fn wake(w: &sim::World) -> Play {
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
        Play {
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
        }
    }

    /// The help-text tag.
    pub fn tag(&self) -> char {
        'z'
    }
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
const STAND_IN: [(SpeciesId, SpeciesId); 2] = [
    (SpeciesId::LAKESTILTS, SpeciesId::GALEWING),
    (SpeciesId::BRACKENMAW, SpeciesId::MANTIS),
];

/// The genome a species' parts are eaten as, and whether it is its own.
fn donor_genome(s: SpeciesId) -> (&'static sim::breed::Genome, bool) {
    if let Some(g) = archetypes::of_species(s) {
        return (g, true);
    }
    let to = STAND_IN
        .iter()
        .find(|(from, _)| *from == s)
        .map_or(SpeciesId::GNAWERS, |(_, to)| *to);
    (
        archetypes::of_species(to).unwrap_or(&archetypes::GNAWER),
        false,
    )
}

impl Play {
    /// What it has eaten most of (the earlier on a tie), if it has eaten.
    fn leaning(&self) -> Option<(SpeciesId, u32)> {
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
}

fn species_name(s: SpeciesId) -> String {
    species::lookup(s).map_or_else(|| format!("#{}", s.0), |s| s.slug())
}

fn item_name(i: Item) -> String {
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
fn say(l: &Line) -> String {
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
fn owns(w: &sim::World) -> bool {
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

impl Session {
    /// Once a frame: the morph at heel, what is underfoot taken up, the blood
    /// the fighter drew and the ward or edge a meal lent (applied round
    /// `advance`, as `loot_a` does armour). `hp_before` is the fighter's
    /// health going into the frame.
    pub(crate) fn morph_frame(&mut self, before: &sim::World, hp_before: i32) -> Vec<String> {
        let Some(p) = self.morph.as_mut() else {
            return Vec::new();
        };
        let mut said = Vec::new();
        let frame = self.w.frame;
        let me = self.w.players[0].pos;
        let reach = t::morph_reach();
        let near = |a: V3| flat_gap(a, me) <= m(reach);

        // What is underfoot.
        let mut k = 0;
        while k < p.ground.len() {
            if near(p.ground[k].1) {
                let (item, _) = p.ground.remove(k);
                said.push(format!("picked up the {}", item_name(item)));
                p.bag.push(item);
            } else {
                k += 1;
            }
        }

        // **A kill's part**: laid where the body fell by the sim
        // (`World::mourn`) and picked up by walking into it, like any trophy;
        // the sim says so in `picked`, and it goes into the same bag. The one
        // rule is the sim's, so this only listens.
        if let Some(item @ Item::Trophy(..)) = self.w.picked[0] {
            said.push(format!("picked up the {}", item_name(item)));
            p.bag.push(item);
        }

        // The morph at heel keeps its distance.
        if p.free {
            let to = V3::new(me.x.sub(p.at.x), Fx::ZERO, me.z.sub(p.at.z));
            let gap = to.len();
            let keep = t::morph_follow();
            if gap.raw() > keep.raw() {
                let step = gap.sub(keep).min(Fx::ratio(1, 5));
                let at = p.at.add(to.scale(step.div(gap)));
                let y =
                    self.w
                        .terrain()
                        .ground_under(V3::new(at.x, me.y.add(Fx::from_int(4)), at.z));
                p.at = V3::new(at.x, y, at.z);
            }
        }

        // The blood drawn this frame (Y's clock), and the edge on it. Only
        // what the fighter's own blow did: a creature hurting another is not
        // blood on their hands, so a hit counts while a blow is active and
        // the creature is near.
        let blow =
            |w: &sim::World| matches!(w.players[0].action, sim::state::Action::Active { .. });
        let mine = blow(before) || blow(&self.w);
        let close = t::morph_sense();
        let mut drawn = 0;
        let edge = p.lent;
        for (i, was) in before.monsters.iter().enumerate() {
            if let (Some(was), Some(now)) = (was, self.w.monsters[i].as_mut())
                && mine
                && now.health < was.health
                && flat_gap(now.pos, me) <= m(close)
            {
                let lost = was.health - now.health;
                drawn += lost;
                if let Some(l) = edge {
                    now.health = (now.health - l.extra(frame, lost)).max(1);
                }
            }
        }
        for (i, was) in before.critters.all.iter().enumerate() {
            let now = &mut self.w.critters.all[i];
            if mine
                && now.health < was.health
                && was.health > 0
                && flat_gap(now.pos, me) <= m(close)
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
        if drawn > 0 && !p.struck {
            p.blows += 1;
        }
        p.struck = drawn > 0;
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
            .zip(self.w.monsters.iter())
            .any(|(a, b)| matches!((a, b), (Some(a), Some(b)) if b.health < a.health))
            || before
                .critters
                .all
                .iter()
                .zip(self.w.critters.all.iter())
                .any(|(a, b)| b.health < a.health && a.health > 0);
        let hers = drawn > 0 || (lost && (owns(before) || owns(&self.w)));
        if hers {
            let second = frame / 60;
            if p.counted != Some(second) {
                p.counted = Some(second);
                p.appetite.fought_for(1);
                p.fought += 1;
            }
        }
        // Its hunger, said as it rises: once a step, in the reply to the
        // blow that took it there.
        if p.free {
            let step = p.appetite.step();
            if step > p.told {
                let n = t::morph_steps().max(1);
                said.push(if p.appetite.hungry() {
                    format!(
                        "the morph is {}: it will eat now ({step} of {n})",
                        hunger_word(step, n)
                    )
                } else {
                    format!("the morph grows {} ({step} of {n})", hunger_word(step, n))
                });
            }
            p.told = step;
        }

        // The ward on a hit taken.
        let hp = self.w.players[0].health;
        if let Some(l) = p.lent
            && hp > 0
            && hp < hp_before
        {
            let back = l.turned(frame, hp_before - hp);
            if back > 0 {
                let full = self.w.players[0].full_health();
                self.w.players[0].health = (hp + back).min(full);
                said.push(format!("the ward turned {back} of {}", hp_before - hp));
            }
        }
        if let Some(l) = p.lent
            && !l.holds(frame)
        {
            p.lent = None;
            said.push("what the morph's meal lent you has gone".to_string());
        }
        said
    }

    /// `bag`, `feed <n>`, `morph`.
    pub(crate) fn morph_cmd(&mut self, cmd: &str, args: &[&str]) -> String {
        let frame = self.w.frame;
        let me = self.w.players[0].pos;
        let Some(p) = self.morph.as_mut() else {
            return err("no_morph", "you have no morph", "`start underfall morph`");
        };
        match cmd {
            "bag" => bag_text(p),
            "morph" => morph_text_full(p, frame),
            _ => feed(p, frame, me, args),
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
        let fallen = self
            .w
            .loose
            .iter()
            .flatten()
            .filter(|l| matches!(l.item, Item::Trophy(..)))
            .map(|l| (l.item, l.at));
        let want: Vec<String> = args.iter().map(|a| a.to_lowercase()).collect();
        let mut best: Option<(f32, Item, V3)> = None;
        for (item, at) in p.ground.iter().copied().chain(fallen) {
            let name = item_name(item);
            // An egg only when asked for by name, as `feed` has it.
            if !want.iter().all(|w| name.contains(w.as_str()))
                || matches!(item, Item::Egg(_)) && !want.iter().any(|w| w == "egg")
            {
                continue;
            }
            let gap = flat_gap(at, me);
            if gap <= TAKE_SEEN && best.is_none_or(|(g, ..)| gap < g) {
                best = Some((gap, item, at));
            }
        }
        let Some((gap, item, at)) = best else {
            return err(
                "nothing_near",
                if args.is_empty() {
                    "no part within reach".to_string()
                } else {
                    format!("no part like `{}` within reach", args.join(" "))
                },
                "`obs` lists `part` lines; `take <name>` goes for the nearest that matches",
            );
        };
        let (x, z) = (m(at.x), m(at.z));
        let go = self.do_intent(&["goto", &format!("{x:.1}"), &format!("{z:.1}"), "8s"]);
        format!("going for the {} ({gap:.0} m).\n{go}", item_name(item))
    }

    /// The morph's and the wreck's lines in `obs`.
    pub(crate) fn morph_text(&self) -> String {
        let Some(p) = self.morph.as_ref() else {
            return String::new();
        };
        let me = self.w.players[0].pos;
        let up = |a: V3| a.add(V3::new(Fx::ZERO, Fx::ratio(1, 2), Fx::ZERO));
        let mut out = String::new();
        let mut seen: Vec<(f32, String)> = Vec::new();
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
            if gap > 90.0 || !self.visible(up(*at)) {
                continue;
            }
            seen.push((
                gap,
                format!(
                    "\npart {} d{gap:.0} {} @{:.1},{:.1}",
                    item_name(*item),
                    bearing_text(self.off_look(at.sub(me))),
                    m(at.x),
                    m(at.z)
                ),
            ));
        }
        if !p.free {
            let gap = flat_gap(p.home, me);
            let sees = self.visible(up(p.home));
            if sees && gap <= 90.0 {
                let carrying = !p.bag.is_empty();
                let what = if carrying && gap <= m(t::morph_sense()) {
                    "rattling: something inside strains at what you carry"
                } else {
                    "still: a shape inside"
                };
                seen.push((
                    gap,
                    format!(
                        "\n{} d{gap:.0} {} @{:.1},{:.1} {what}",
                        "cage",
                        bearing_text(self.off_look(p.home.sub(me))),
                        m(p.home.x),
                        m(p.home.z)
                    ),
                ));
            }
        }
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.extend(seen.into_iter().map(|s| s.1));
        if p.free {
            let gap = flat_gap(p.at, me);
            let (step, n) = (p.appetite.step(), t::morph_steps().max(1));
            let pose = if p.appetite.hungry() {
                if p.bag.is_empty() {
                    "hungry, nothing in your pack to give it"
                } else {
                    "hungry, eyes on your pack: it will eat"
                }
            } else {
                "not hungry"
            };
            let gap_text = format!("hunger {step} of {n} ({})", hunger_word(step, n));
            out.push_str(&format!(
                "\nmorph d{gap:.1} {} follows; {gap_text}; {pose}",
                bearing_text(self.off_look(p.at.sub(me)))
            ));
            if let Some(l) = p.lent.filter(|l| l.holds(self.w.frame)) {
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

/// A hunger step in a word: `0` is just fed, `n` is eating.
fn hunger_word(step: i32, n: i32) -> &'static str {
    const WORDS: [&str; 5] = ["sated", "stirring", "restless", "keen", "hungry"];
    WORDS[(step.clamp(0, n) * 4 / n.max(1)) as usize]
}

fn bag_text(p: &Play) -> String {
    if p.bag.is_empty() {
        return "bag: empty".to_string();
    }
    let items: Vec<String> = p
        .bag
        .iter()
        .enumerate()
        .map(|(i, it)| format!("{}) {}", i + 1, item_name(*it)))
        .collect();
    format!("bag: {}", items.join("  "))
}

/// `morph`: what it is, and how hungry.
fn morph_text_full(p: &Play, frame: u32) -> String {
    if !p.free {
        return "you have no morph with you".to_string();
    }
    let caps = sim::breed::plan::assess(&p.morph.genome).caps;
    let more = if p.morph.grown() {
        format!(
            ", stage {} of {}",
            p.morph.tier.min(t::morph_stages() as u8),
            t::morph_stages()
        )
    } else {
        String::new()
    };
    let lean = p.leaning().map_or(String::new(), |(s, n)| {
        format!("; leaning {} ({n} parts eaten)", species_name(s))
    });
    format!(
        "morph: {} {}, {} meals, grown {:.0}%{more}{}{}{lean}; hunger {} of {}; refused {} times; {} blows struck; {} s fought",
        p.morph.stage(),
        if p.morph.of == Morph::UNFORMED {
            "formless".to_string()
        } else {
            species_name(SpeciesId(p.morph.of))
        },
        p.meals,
        p.morph.growth.to_f32_for_render() * 100.0,
        if caps.flies { ", flies" } else { "" },
        if caps.burrows { ", burrows" } else { "" },
        p.appetite.step(),
        t::morph_steps().max(1),
        p.refusals,
        p.blows,
        p.fought
    ) + &p
        .lent
        .filter(|l| l.holds(frame))
        .map_or(String::new(), |l| {
            format!("; lent {:?} {}s", l.virtue, l.left(frame) / 60)
        })
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}

/// How far off `take` will go for a part.
const TAKE_SEEN: f32 = 30.0;

/// Which bag slot a `feed` names: a number, or the words of a name (every
/// word held by it; an egg only if the words say `egg`, so a part is never
/// the egg by mistake). `Err` is the reply that says what to say instead.
fn which(p: &Play, words: &[&str]) -> Result<usize, String> {
    if let Some(n) = words.first().and_then(|a| a.parse::<usize>().ok()) {
        if n == 0 || n > p.bag.len() {
            return Err(err(
                "no_item",
                format!("no item {n}"),
                &format!("{}; `bag` lists what you carry", bag_text(p)),
            ));
        }
        return Ok(n - 1);
    }
    let want: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let eggs = want.iter().any(|w| w == "egg");
    let hits: Vec<usize> = (0..p.bag.len())
        .filter(|&i| {
            let name = item_name(p.bag[i]);
            (eggs || !matches!(p.bag[i], Item::Egg(_)))
                && want.iter().all(|w| name.contains(w.as_str()))
        })
        .collect();
    let Some(&first) = hits.first() else {
        return Err(err(
            "no_item",
            format!("nothing in your pack is `{}`", words.join(" ")),
            &format!("{}; `feed <n>` or `feed <name>`", bag_text(p)),
        ));
    };
    let name = item_name(p.bag[first]);
    if hits.iter().any(|&i| item_name(p.bag[i]) != name) {
        return Err(err(
            "ambiguous",
            format!("`{}` is more than one thing in your pack", words.join(" ")),
            &format!("{}; say more of the name", bag_text(p)),
        ));
    }
    Ok(first)
}

/// `feed <n>` or `feed <name>`; `yes` after an egg's name to let it restart
/// a morph that has grown.
fn feed(p: &mut Play, frame: u32, me: V3, args: &[&str]) -> String {
    let confirmed = args.iter().any(|a| matches!(*a, "yes" | "confirm"));
    let words: Vec<&str> = args
        .iter()
        .copied()
        .filter(|a| !matches!(*a, "yes" | "confirm"))
        .collect();
    if words.is_empty() {
        return err(
            "usage",
            "feed wants a number or a name",
            &format!(
                "feed <n> or feed <name>, as in `feed talon`; {}",
                bag_text(p)
            ),
        );
    }
    let i = match which(p, &words) {
        Ok(i) => i,
        Err(e) => return e,
    };
    // Something has to be there to eat it.
    let there = p.free || flat_gap(p.home, me) <= m(t::morph_reach());
    if !there {
        return err("nothing_here", "there is nothing here to feed", "");
    }
    let item = p.bag[i];
    if p.appetite.ask().is_err() {
        p.refusals += 1;
        // The one reason there is: it is not hungry. No part is refused for
        // what it is, and the reply says so.
        let (step, n) = (p.appetite.step(), t::morph_steps().max(1));
        return format!(
            "the morph is not hungry yet ({}, hunger {step} of {n}): it turns from the {} and it stays in your pack. It is not the part; it fills as you fight creatures (a second of fighting at a time).\n{}",
            hunger_word(step, n),
            item_name(item),
            bag_text(p)
        );
    }
    // An egg starts a morph over: not by a slip of a number.
    if matches!(item, Item::Egg(_)) && p.morph.generation > 0 && !confirmed {
        return err(
            "restarts_it",
            format!(
                "the {} would start your morph over (now {} {}, {} meals)",
                item_name(item),
                p.morph.stage(),
                p.morph_kind(),
                p.meals
            ),
            &format!("`feed {} yes` if you mean it; {}", i + 1, bag_text(p)),
        );
    }
    p.bag.remove(i);
    p.appetite.ate();
    p.told = 0;
    p.meals += 1;
    let mut out = format!("the morph eats the {}.", item_name(item));
    if !p.free {
        p.free = true;
        out.push_str(" The bars give way; it comes out after you.");
    }
    match item {
        Item::Egg(s) => {
            if let Some(g) = archetypes::of_species(s) {
                p.morph.eat_egg(g, s.0);
            }
            p.eaten.clear();
            out.push_str(&format!(" It starts over as a young {}.", species_name(s)));
        }
        Item::Trophy(k, s) => {
            p.tally(s);
            // A grown morph is pulled toward what it has eaten most, not
            // only toward this part's creature: that is what it is turning
            // into. A young one takes each part as it comes.
            let grown = p.morph.grown();
            let lean = p.leaning().map_or(s, |(l, _)| l);
            let from = if grown { lean } else { s };
            let (g, own) = donor_genome(from);
            let tier = p.morph.tier;
            let f = p.morph.eat(k, g);
            let lines: Vec<String> = f.iter().map(say).collect();
            if !lines.is_empty() {
                out.push_str(&format!(" {}.", capital(&lines.join("; "))));
            }
            if p.morph.tier > tier {
                out.push_str(&format!(
                    " It has passed a stage: now {} ({} of {}).",
                    p.morph.stage(),
                    p.morph.tier,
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
                    species_name(
                        STAND_IN
                            .iter()
                            .find(|(a, _)| *a == from)
                            .map_or(SpeciesId::GNAWERS, |(_, b)| *b)
                    )
                ));
            }
            let l = Lent::of(k, frame);
            p.lent = Some(l);
            out.push_str(match l.virtue {
                Virtue::Ward => " Something hard settles over you.",
                Virtue::Edge => " Your hands feel sharper.",
            });
        }
        // The Novice's wreck is taken with `take`, never fed.
        Item::Gear(_) => {}
    }
    out.push('\n');
    out.push_str(&bag_text(p));
    out
}

impl Play {
    /// What it is, by name: its egg's creature, or what it leans toward.
    fn morph_kind(&self) -> String {
        if self.morph.of != Morph::UNFORMED {
            species_name(SpeciesId(self.morph.of))
        } else if let Some((s, _)) = self.leaning() {
            format!("thing leaning {}", species_name(s))
        } else {
            "formless thing".to_string()
        }
    }
}
