//! **The morph in the wreck, as the rig sees it** (systems morph cuts X and
//! Y, `docs/world/systems/morph-x.md` and `morph-y.md`):
//! `start underfall morph-x` and `start underfall morph-y`.
//!
//! The rules of *when it eats* and *what a meal lends* are `sim::appetite`;
//! the morph and its feeding are `sim::breed::morph`. This is the part that
//! is the player's own game's, as `game::bag` is: what lies in the wreck, the
//! bag, the morph at heel, and the words for all of it. None of it is in the
//! `World`. The wreck is a table here (the Underfall's own coordinates, the
//! Lip, behind the spawn); the place would have to hold it.

use sim::appetite::{Appetite, Lent, Rule, Virtue};
use sim::breed::archetypes;
use sim::breed::cross::TrophyKind;
use sim::breed::morph::{Line, Morph};
use sim::fixed::Fx;
use sim::keep::Item;
use sim::math::V3;
use sim::species::{self, SpeciesId};
use sim::tuning as t;

use crate::{Session, bearing_text, err, flat_gap, m};

/// Which cut.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Cut {
    X,
    Y,
}

/// What the wreck holds, as offsets from where the fighter wakes (metres
/// east, metres north): the crate or cage with the morph, an egg beside it,
/// and parts that stand in for what creatures will drop. Three of them are
/// the same easy part on purpose: they are what a spammer would feed.
const CRATE: (i32, i32) = (-9, -22);
const WRECK: [(Item, i32, i32); 6] = [
    (Item::Egg(SpeciesId::HORNBACK), -6, -20),
    (Item::Trophy(TrophyKind::Tooth, SpeciesId::GNAWERS), 0, -14),
    (Item::Trophy(TrophyKind::Tooth, SpeciesId::GNAWERS), -3, -17),
    (
        Item::Trophy(TrophyKind::Tooth, SpeciesId::GNAWERS),
        -14,
        -19,
    ),
    (
        Item::Trophy(TrophyKind::Feather, SpeciesId::GALEWING),
        -15,
        -26,
    ),
    (Item::Trophy(TrophyKind::Horn, SpeciesId::HORNBACK), -4, -27),
];

/// What a morph session holds.
pub(crate) struct Play {
    cut: Cut,
    appetite: Appetite,
    /// Y: what the last meal lends.
    lent: Option<Lent>,
    morph: Morph,
    bag: Vec<Item>,
    ground: Vec<(Item, V3)>,
    /// The crate (X) or the cage (Y).
    home: V3,
    /// Out of the crate or the cage, and at heel.
    free: bool,
    at: V3,
    meals: u32,
    refusals: u32,
}

impl Play {
    pub fn wake(cut: Cut, w: &sim::World) -> Play {
        let terrain = w.terrain();
        let me = w.players[0].pos;
        let place = |dx: i32, dz: i32| {
            let (x, z) = (me.x.add(Fx::from_int(dx)), me.z.add(Fx::from_int(dz)));
            let y = terrain.ground_under(V3::new(x, me.y.add(Fx::from_int(4)), z));
            V3::new(x, y, z)
        };
        let base = archetypes::of_species(SpeciesId::GNAWERS)
            .copied()
            .unwrap_or(archetypes::RIDGEBACK);
        let home = place(CRATE.0, CRATE.1);
        Play {
            cut,
            appetite: Appetite::new(match cut {
                Cut::X => Rule::Clock,
                Cut::Y => Rule::Blood,
            }),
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
        }
    }

    /// The help-text tag of this cut.
    pub fn tag(&self) -> char {
        match self.cut {
            Cut::X => 'x',
            Cut::Y => 'y',
        }
    }
}

fn kind_name(k: TrophyKind) -> String {
    format!("{k:?}").to_lowercase()
}

fn species_name(s: SpeciesId) -> String {
    species::lookup(s).map_or_else(|| format!("#{}", s.0), |s| s.slug())
}

fn item_name(i: Item) -> String {
    match i {
        Item::Egg(s) => format!("{} egg", species_name(s)),
        Item::Trophy(k, s) => format!("{} {}", species_name(s), kind_name(k)),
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

        // X: walk up to the blob under the crate and it takes to heel.
        if p.cut == Cut::X && !p.free && near(p.home) {
            p.free = true;
            said.push("the blob under the crate stirs, rises and follows you".to_string());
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
        p.appetite.bled(drawn);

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
            return err(
                "no_morph",
                "you have no morph",
                "`start underfall morph-x` or `morph-y`",
            );
        };
        match cmd {
            "bag" => bag_text(p),
            "morph" => morph_text_full(p, frame),
            _ => {
                let Some(n) = args.first().and_then(|a| a.parse::<usize>().ok()) else {
                    return err("usage", "feed wants a number", "feed <n>; `bag` lists them");
                };
                if n == 0 || n > p.bag.len() {
                    return err(
                        "no_item",
                        format!("no item {n}"),
                        "`bag` lists what you carry",
                    );
                }
                // Something has to be there to eat it.
                let there = if p.free {
                    true
                } else {
                    flat_gap(p.home, me) <= m(t::morph_reach())
                };
                if !there {
                    return err("nothing_here", "there is nothing here to feed", "");
                }
                let item = p.bag[n - 1];
                if p.appetite.ask(frame).is_err() {
                    p.refusals += 1;
                    return match p.cut {
                        Cut::X => format!(
                            "the morph turns its head from the {}. The {} stays in your pack.",
                            item_name(item),
                            item_name(item)
                        ),
                        Cut::Y => format!(
                            "the morph sniffs the {}, lets it drop, and goes back to its place. You pick it up again.",
                            item_name(item)
                        ),
                    };
                }
                p.bag.remove(n - 1);
                p.appetite.ate(frame);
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
                        out.push_str(&format!(" It starts over as a young {}.", species_name(s)));
                    }
                    Item::Trophy(k, s) => {
                        if let Some(g) = archetypes::of_species(s) {
                            let f = p.morph.eat(k, g);
                            let lines: Vec<String> = f.iter().map(say).collect();
                            if !lines.is_empty() {
                                out.push_str(&format!(" {}.", capital(&lines.join("; "))));
                            }
                        }
                        if p.cut == Cut::Y {
                            let l = Lent::of(k, frame);
                            p.lent = Some(l);
                            out.push_str(match l.virtue {
                                Virtue::Ward => " Something hard settles over you.",
                                Virtue::Edge => " Your hands feel sharper.",
                            });
                        }
                    }
                }
                out
            }
        }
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
        for (item, at) in &p.ground {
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
                let what = match p.cut {
                    Cut::X => "a limp blob under a split crate".to_string(),
                    Cut::Y => {
                        let carrying = !p.bag.is_empty();
                        if carrying && gap <= m(t::morph_sense()) {
                            "rattling: something inside strains at what you carry".to_string()
                        } else {
                            "still: a shape inside".to_string()
                        }
                    }
                };
                seen.push((
                    gap,
                    format!(
                        "\n{} d{gap:.0} {} @{:.1},{:.1} {what}",
                        if p.cut == Cut::X { "thing" } else { "cage" },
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
            let hungry = p.appetite.hungry(self.w.frame);
            let pose = match (p.cut, hungry, p.bag.is_empty()) {
                (_, _, true) => "follows",
                (Cut::X, true, false) => "follows, nosing at your pack",
                (Cut::X, false, false) => "lies by your foot, not looking at your pack",
                (Cut::Y, true, false) => "follows, restless, eyes on your pack",
                (Cut::Y, false, false) => "follows, calm",
            };
            out.push_str(&format!(
                "\nmorph d{gap:.1} {} {pose}",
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

/// `morph`: what it is. The state of its stomach is not here: it is in how
/// it carries itself in `obs`.
fn morph_text_full(p: &Play, frame: u32) -> String {
    if !p.free {
        return "you have no morph with you".to_string();
    }
    let of = if p.morph.of == Morph::UNFORMED {
        "formless".to_string()
    } else {
        format!("a young {}", species_name(SpeciesId(p.morph.of)))
    };
    let caps = sim::breed::plan::assess(&p.morph.genome).caps;
    format!(
        "morph: {of}, {} meals, grown {:.0}%{}{}; refused {} times",
        p.meals,
        p.morph.growth.to_f32_for_render() * 100.0,
        if caps.flies { ", flies" } else { "" },
        if caps.burrows { ", burrows" } else { "" },
        p.refusals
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
