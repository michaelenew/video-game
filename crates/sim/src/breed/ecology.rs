//! **The ecology run, first half: who eats whom, how many there are, who
//! dies out and what replaces it** (`docs/world/creatures/generator/ecology.md`).
//!
//! The generator breeds each place's kinds one at a time, for their fit to
//! the place and the way they fight. Nothing in it asks whether the kinds
//! can *live together*: a place of forty kinds, a third of them hunters, has
//! to have something for each of them to eat. This file asks, offline, with
//! the baked rows of a place ([`super::bred::TABLE`], by
//! [`super::world::kinds_of`]) and nothing else:
//!
//! 1. **The web** ([`bite`], [`Web`]): who can eat whom, derived from the
//!    genes by rules that each carry their reason -- size, medium, who can
//!    be climbed to, dug out or flown to, senses against hiding, armour and
//!    swarming -- plus the place's own food ([`FoodWhere`]: browse and graze,
//!    filter food in the water, carrion).
//! 2. **The head counts** ([`Model::season`], [`Model::run`]): a
//!    discrete-time population model, many seasons of births by food got
//!    and deaths by being eaten, by starving and by age. Each kind settles
//!    to a count or dies out, and a die-off says why ([`Cause`]).
//! 3. **The mutation** ([`Model::refill`]): a kind that dies out may be
//!    replaced by a mutant of a survivor, bred with [`cross::mutate`] and
//!    [`cross::breed`] at [`RATES`] (the form, mind and organ rates on),
//!    that still passes every gate the generator holds a kind to --
//!    coherence ([`habitat::plausible`]), no contradicting genes
//!    ([`habitat::presentable`]), no slab, a shape and a silhouette not
//!    near any survivor's ([`shape::distance`], [`shape::silhouette_distance`])
//!    -- and that can live in the web as it stands ([`Model::viable`]).
//!    This is how the web refills. A run caps the replacements.
//!
//! The placement from where each kind feeds and dens is
//! [`super::ecology_place`]; the baked result is [`super::ecology_baked`].
//!
//! **It is offline and deterministic**: integer arithmetic only (the
//! crate has no floating point), one seed ([`Rng`]), no hash iteration, so
//! the same command gives the same table on every machine. It allocates, as
//! [`super::search`] does, and is never run in a frame.
//!
//! **What the numbers are**: a *head* is one animal (a swarm kind counts its
//! members), an *energy unit* is what a body of that mass is worth, and a
//! season is a stretch in which a body eats a share of its own weight.
//! They are guesses in the units of this file, judged by the sense of what
//! settles and by looking at the report, like the rest of the generator's
//! tables; none of them is a feel number.

use super::build::length_m;
use super::cross;
use super::habitat::{self, Band, Cell, Feeding, FoodWhere, Habitat, Mode};
use super::plan::assess;
use super::search::{KEEP_FLOOR, PLAUSIBLE_FLOOR, RATES};
use super::shape::{self, MIN_APART, MIN_SILHOUETTE, Shape, Silhouette};
use super::{Fear, Genome, Hide, Medium, Rng, fx};
use crate::fixed::Fx;

// ---------------------------------------------------------------------------
// What a kind is, for eating
// ---------------------------------------------------------------------------

/// How finely a head count is held: a count is this many to the head, so a
/// season that takes a tenth of a head from a handful is not rounded away.
pub const SCALE: i64 = 256;

/// The base foods a place offers, as indexes into a kind's food ease.
pub const FLOOR: usize = 0;
pub const WATER: usize = 1;
pub const ALOFT: usize = 2;
/// How many base foods there are.
pub const FOODS: usize = 3;

/// The names of the base foods, for the report.
pub const FOOD_NAMES: [&str; FOODS] = ["grass and litter", "mat and plankton", "debris from above"];

/// **A kind, as eating sees it**: everything a rule below reads, taken from
/// the genes once.
#[derive(Clone, Copy, Debug)]
pub struct Traits {
    pub cell: Cell,
    /// Body length, centimetres.
    pub len: i64,
    /// What the body is worth to something that eats it, in energy units
    /// (length cubed, scaled so a metre is a thousand).
    pub mass: i64,
    /// What one head eats in a season (metabolism: three times mass to the
    /// three quarters).
    pub need: i64,
    /// Births a season a well-fed head makes, in thousandths: small things
    /// breed faster.
    pub growth: i64,
    /// Deaths a season to age and accident, in thousandths of a count.
    pub natural: i64,
    /// Below this many heads a kind is gone: a pair, a flock of six, a
    /// swarm of sixteen.
    pub nmin: i64,
    pub medium: Medium,
    pub clings: bool,
    pub burrows: bool,
    pub flies: bool,
    /// Throws something, so reaches what it cannot walk to.
    pub spits: bool,
    pub armoured: bool,
    /// Runs from the large, or bolts with its herd.
    pub wary: bool,
    pub smells: bool,
    pub feels: bool,
    /// How many are drawn as one swarm; nought for a body.
    pub swarm: i64,
    /// How well it hides, thousandths: lying in wait, digging in, being
    /// tiny.
    pub stealth: i64,
    /// How well it finds, thousandths, by the light of the place.
    pub detect: i64,
    /// The share of the kind that no predator can reach in a season,
    /// thousandths: what hides, digs in or wears a shell.
    pub refuge: i64,
}

/// Integer square root, rounded down.
pub(crate) fn isqrt(n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// `m` to the three quarters, in the units of `m`, to a hundredth.
fn pow_three_quarters(m: i64) -> i64 {
    // sqrt(m) * m^(1/4), each carried at a hundred times its size.
    let half = isqrt(m * 10_000);
    let quarter = isqrt(isqrt(m * 100_000_000));
    half * quarter / 10_000
}

fn permille(x: Fx) -> i64 {
    (x.raw() as i64 * 1000) >> 16
}

impl Traits {
    /// Read a genome's eating traits in a place. The light of the place
    /// decides which eyes count ([`habitat::perceives`]).
    pub fn of(g: &Genome, h: &Habitat) -> Traits {
        let cell = habitat::cell_of(g);
        let len = ((length_m(g.sliders.size).raw() as i64) * 100) >> 16;
        let mass = len * len * len / 1000;
        let need = (3 * pow_three_quarters(mass.max(1))).max(1);
        let caps = assess(g).caps;
        let s = &g.mind.senses;
        let armoured = g.form.ball
            || (matches!(g.minors.hide, Hide::Shell | Hide::Plates) && g.sliders.guard >= fx(1, 2));
        let swarm = g.mind.swarm.count as i64;
        let lit = h.light >= fx(1, 2);
        let detect = permille(habitat::perceives(g, lit));
        // Hiding: lying still, digging in, being small. A swarm is the one
        // body that is hard to see because it is everywhere.
        let mut stealth = 0;
        if g.mind.ambush || g.mind.lure {
            stealth += 450;
        }
        if caps.burrows {
            stealth += 350;
        }
        if cell.band == Band::Tiny {
            stealth += 200;
        }
        if g.mind.shy {
            stealth += 100;
        }
        let stealth = stealth.min(900);
        let mut refuge = 100 + stealth / 3;
        if armoured {
            refuge += 100;
        }
        if caps.burrows {
            refuge += 150;
        }
        let nmin = if swarm > 0 {
            16
        } else if g.mind.fear == Fear::Flock {
            6
        } else {
            2
        };
        Traits {
            cell,
            len,
            mass,
            need,
            growth: 150 + 900 * 100 / (100 + len),
            natural: 40 + 400 / (10 + len / 10),
            nmin,
            medium: g.form.medium,
            clings: caps.clings,
            burrows: caps.burrows,
            flies: caps.flies,
            spits: g.organ.spit || g.organ.magic == super::Magic::Fire,
            armoured,
            wary: g.mind.fear != Fear::Fight,
            smells: s.smell,
            feels: s.vibration,
            swarm,
            stealth,
            detect,
            refuge: refuge.min(750),
        }
    }

    /// Whether it lives on, in or about water at all.
    pub fn wet(&self) -> bool {
        self.medium != Medium::Land
    }
}

// ---------------------------------------------------------------------------
// Who eats whom
// ---------------------------------------------------------------------------

/// **One way of taking another**: how easy it is, thousandths, and the
/// reason it is as easy as it is, in the words the report uses.
#[derive(Clone, Copy, Debug)]
pub struct Bite {
    pub ease: i64,
    pub why: &'static str,
}

/// The least ease that is an edge of the web: under a twentieth a hunter
/// cannot make a living of it.
pub const EDGE: i64 = 50;

/// **Can `p` take `q` as prey in this place**, and how easily? The rules, in
/// the order they are asked, each a reason in its own right:
///
/// 1. *Only a hunter hunts.* The grazers eat the ground, the filter feeders
///    the water, the scavengers the dead.
/// 2. *Size.* Prey longer than the hunter is too big (an ambusher pins
///    a quarter over); under a seventh of its length is not worth it; a
///    third to its own length is the best. A swarm bites as one body three
///    times its member's length.
/// 3. *Medium.* A swimmer does not reach a land animal, nor a walker one
///    that lives in the water; an amphibian is met half way.
/// 4. *Reach.* What clings to a wall is out of reach of what cannot climb,
///    unless the hunter is tall; what flies is out of reach of what does
///    not fly or throw; what is dug in is found only by what smells or feels
///    the ground.
/// 5. *Senses against hiding.* What the hunter perceives in this light,
///    against how well the prey hides in this much cover.
/// 6. *Defence.* Armour, a swarm's scatter, a wary herd.
pub fn bite(p: &Traits, q: &Traits, h: &Habitat) -> Result<Bite, &'static str> {
    if p.cell.feeding != Feeding::Hunt {
        return Err("it does not hunt");
    }
    let eff = p.len * if p.swarm > 0 { 3 } else { 1 };
    let ratio = q.len * 1000 / eff.max(1);
    // An ambusher takes what it can pin, a quarter over its own length;
    // the rest, nothing as long as itself.
    let most = if p.cell.mode == Mode::Ambush {
        1250
    } else {
        1000
    };
    if ratio > most {
        return Err("too big to take");
    }
    if ratio < 140 {
        return Err("too small to be worth the chase");
    }
    let (mut ease, mut why): (i64, &'static str) = if ratio >= 350 {
        (1000, "a fair size for it")
    } else {
        (
            (ratio - 120) * 1000 / 230,
            "small for it, so not worth much",
        )
    };
    match (p.medium, q.medium) {
        (Medium::Water, Medium::Land) => return Err("a swimmer cannot reach a land animal"),
        (Medium::Land, Medium::Water) => return Err("a walker cannot reach what lives in water"),
        (a, b) if a != b => {
            ease = ease * 600 / 1000;
            why = "met half way between land and water";
        }
        _ => {}
    }
    if q.clings && !(p.clings || p.flies || p.spits) {
        if p.len >= 300 {
            ease = ease * 500 / 1000;
            why = "tall enough to reach a wall's foot";
        } else {
            return Err("its prey clings up a wall it cannot climb");
        }
    }
    if q.flies {
        if p.flies {
            // An equal in the air.
        } else if p.spits {
            ease = ease * 500 / 1000;
            why = "throws at what flies";
        } else {
            return Err("its prey flies out of reach");
        }
    }
    if q.burrows {
        if p.burrows || p.smells || p.feels {
            ease = ease * 500 / 1000;
            why = "digs out, smells or feels what is dug in";
        } else {
            return Err("its prey is dug in and unheard");
        }
    }
    let hide = q.stealth * permille(h.cover) / 1000;
    let sense = (p.detect + 250 - hide).clamp(0, 1000);
    if sense < 100 {
        return Err("its prey hides better than it perceives");
    }
    ease = ease * (500 + sense / 2) / 1000;
    if q.armoured && p.len < 2 * q.len && !p.spits {
        ease = ease * 500 / 1000;
        why = "armoured prey, hard to open";
    }
    if q.swarm > 0 {
        ease = ease * 600 / 1000;
        why = "a swarm scatters from it";
    }
    if q.wary {
        ease = ease * 800 / 1000;
    }
    if p.cell.mode == Mode::Ambush && q.cell.mode != Mode::Ambush {
        ease = ease * 900 / 1000;
    }
    if ease < EDGE {
        return Err("too hard a catch to live on");
    }
    Ok(Bite { ease, why })
}

/// **How well a kind eats each base food** of a place, thousandths: the
/// grazers have the ground (or, where it is bare, the lake mat and what the
/// falls throw down); the browsers what is held up; the filter feeders the
/// water; the small scavengers what falls and rots.
pub fn base_ease(p: &Traits, h: &Habitat) -> [i64; FOODS] {
    let mut e = [0; FOODS];
    let has = |w: FoodWhere| h.food_where.has(w);
    let land = p.medium != Medium::Water;
    let wet = p.wet();
    match p.cell.feeding {
        Feeding::Graze => {
            if has(FoodWhere::FLOOR) && land {
                e[FLOOR] = 1000;
            }
            if has(FoodWhere::WATER) {
                e[WATER] = if wet { 1000 } else { 350 };
            }
            if has(FoodWhere::ALOFT) && land && !has(FoodWhere::FLOOR) {
                e[ALOFT] = 450;
            }
        }
        Feeding::Browse => {
            if has(FoodWhere::ALOFT) && land {
                e[ALOFT] = 1000;
            }
            if has(FoodWhere::FLOOR) && land {
                e[FLOOR] = 250;
            }
        }
        Feeding::Filter => {
            if has(FoodWhere::WATER) && wet {
                e[WATER] = 1000;
            }
        }
        Feeding::Scavenge => {
            if has(FoodWhere::ALOFT) && p.cell.band <= Band::Small {
                e[ALOFT] = 300;
            }
        }
        Feeding::Hunt => {}
    }
    e
}

/// **How well a kind takes carrion**, thousandths: a scavenger by its nose
/// and its eyes, less if it lives in the water (it is the water's share
/// only).
pub fn carrion_ease(p: &Traits) -> i64 {
    if p.cell.feeding != Feeding::Scavenge {
        return 0;
    }
    let mut e = 450;
    if p.smells {
        e += 350;
    }
    if p.detect >= 300 {
        e += 200;
    }
    if p.medium == Medium::Water {
        e = e * 500 / 1000;
    }
    e.min(1000)
}

/// What a place offers, per season, in energy units: the richness of its
/// food times [`SUPPLY`], shared between the base foods it has (weights 3,
/// 3 and 2 for the ground, the water and what falls), and a trickle of
/// carrion (what the falls wash down dead, an eighth of the whole).
#[derive(Clone, Copy, Debug)]
pub struct Supply {
    pub food: [i64; FOODS],
    pub trickle: i64,
    /// Carrion lying at the start: the Underfall's carcass.
    pub stock: i64,
}

/// Energy units a place of richness one offers a season (the scale of the
/// whole model: a one-metre grazer eats about 530 a season).
pub const SUPPLY: i64 = 5_000_000;

pub fn supply_of(h: &Habitat) -> Supply {
    let total = permille(h.food) * SUPPLY / 1000;
    let weights = [
        if h.food_where.has(FoodWhere::FLOOR) {
            3
        } else {
            0
        },
        if h.food_where.has(FoodWhere::WATER) {
            3
        } else {
            0
        },
        if h.food_where.has(FoodWhere::ALOFT) {
            2
        } else {
            0
        },
    ];
    let sum: i64 = weights.iter().sum::<i64>().max(1);
    let mut food = [0; FOODS];
    for i in 0..FOODS {
        food[i] = total * weights[i] / sum;
    }
    let carcass = h.food_where.has(FoodWhere::CARCASS);
    Supply {
        food,
        trickle: total / 16,
        stock: if carcass { total / 2 } else { 0 },
    }
}

// ---------------------------------------------------------------------------
// The model
// ---------------------------------------------------------------------------

/// Why a kind died out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Nothing in this place is food to it, from the first season.
    NothingToEat,
    /// What it ate died out (the kinds, by index).
    FoodGone(Vec<usize>),
    /// Crowded off food it shares by a kind that took more (index).
    Crowded(usize),
    /// The food its size class is given is too thin to feed even a pair of
    /// bodies this size: its need outgrows what the place gives.
    TooThin,
    /// Eaten out, by these kinds.
    Eaten(Vec<usize>),
}

/// One kind in the run.
#[derive(Clone, Debug)]
pub struct Member {
    pub genome: Genome,
    pub traits: Traits,
    /// The table row it is, or `None` for a mutant.
    pub row: Option<usize>,
    /// The kind it is a mutant of, if it is one.
    pub parent: Option<usize>,
    pub born: usize,
    /// The season it fell below [`Traits::nmin`], and why.
    pub died: Option<(usize, Cause)>,
}

/// A season's account for one kind.
#[derive(Clone, Copy, Default, Debug)]
pub struct Tally {
    /// What it wanted and what it got, energy units.
    pub demand: i64,
    pub got: i64,
    /// Heads, in [`SCALE`]ths: born, eaten, starved, dead of age.
    pub born: i64,
    pub eaten: i64,
    pub starved: i64,
    pub aged: i64,
}

/// The state of the web at a season.
#[derive(Clone, Debug)]
pub struct State {
    /// Heads in [`SCALE`]ths, a kind each.
    pub n: Vec<i64>,
    /// Carrion lying about, energy units.
    pub carrion: i64,
    pub rng: Rng,
}

/// A kind's account over a window of seasons, for the report.
#[derive(Clone, Copy, Default, Debug)]
pub struct Window {
    pub sum: i64,
    pub seasons: i64,
    pub min: i64,
    pub max: i64,
    pub eaten: i64,
    pub starved: i64,
    pub aged: i64,
    pub born: i64,
}

/// The ecology of a place.
pub struct Model {
    pub place: usize,
    pub hab: Habitat,
    pub supply: Supply,
    pub members: Vec<Member>,
    /// `bite[p][q]`: ease of predator `p` taking prey `q`, nought for no.
    pub bite: Vec<Vec<i64>>,
    pub base: Vec<[i64; FOODS]>,
    pub carrion: Vec<i64>,
}

/// How many candidates fell at each gate of one search for a replacement.
#[derive(Clone, Copy, Default, Debug)]
pub struct Gates {
    pub tried: usize,
    /// Already seen.
    pub copies: usize,
    /// Contradicting genes, a slab, incoherent, or no room to fly.
    pub cheap: usize,
    /// Too near a survivor's body or silhouette.
    pub near: usize,
    /// Could not live in the web as it stands.
    pub trial: usize,
    /// Overflowed the builder, or scored under the keep floor.
    pub dear: usize,
}

/// One replacement, for the report.
#[derive(Clone, Debug)]
pub struct Replacement {
    pub season: usize,
    /// The kind that had died out.
    pub replaces: usize,
    /// The new member.
    pub member: usize,
    pub parent: usize,
    /// How it was made: "mutation" or "cross with <kind>".
    pub how: String,
    pub gates: Gates,
    pub score: Fx,
}

/// What a run says.
pub struct Report {
    pub model: Model,
    pub state: State,
    pub window: Vec<Window>,
    pub replacements: Vec<Replacement>,
    /// Kinds no mutant was found for, and where the candidates fell.
    pub failures: Vec<(usize, Gates)>,
    pub seasons: usize,
}

/// How a run goes.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub seed: u64,
    /// Seasons in all.
    pub seasons: usize,
    /// Seasons averaged over at the end for a settled count.
    pub window: usize,
    /// The most replacements per run.
    pub cap: usize,
    /// The hunters come in at this season, three times their minimum
    /// each, once the grazers and the filter feeders have filled the place.
    pub arrive: usize,
    /// The web is let settle this long before anything is replaced: a kind
    /// that fell in the first seasons fell to the start, not to the place.
    pub settle: usize,
    /// No replacement is made after this season, so the last of them has
    /// time to settle.
    pub refill_until: usize,
    /// How many candidates one replacement tries at most.
    pub tries: usize,
    /// The seasons a candidate is trialled for.
    pub trial: usize,
}

/// The committed run: `cargo run --release -p sim --bin ecology` and
/// `tests/ecology.rs`.
pub const PLAN: Plan = Plan {
    seed: 0x6e6e_2026_1218,
    seasons: 700,
    window: 100,
    cap: 8,
    arrive: 25,
    settle: 50,
    refill_until: 400,
    tries: 2500,
    trial: 120,
};

impl Model {
    /// A web of these genomes (`(row, genome)`), in this place.
    pub fn new(place: usize, rows: &[(usize, Genome)]) -> Model {
        let hab = habitat::PLACES[place];
        let supply = supply_of(&hab);
        let mut m = Model {
            place,
            hab,
            supply,
            members: Vec::new(),
            bite: Vec::new(),
            base: Vec::new(),
            carrion: Vec::new(),
        };
        for (row, g) in rows {
            m.add(*g, Some(*row), None, 0);
        }
        m
    }

    /// Add a kind and work out its edges both ways.
    pub fn add(
        &mut self,
        g: Genome,
        row: Option<usize>,
        parent: Option<usize>,
        born: usize,
    ) -> usize {
        let t = Traits::of(&g, &self.hab);
        let i = self.members.len();
        self.members.push(Member {
            genome: g,
            traits: t,
            row,
            parent,
            born,
            died: None,
        });
        for r in self.bite.iter_mut() {
            r.push(0);
        }
        self.bite.push(vec![0; i + 1]);
        for j in 0..=i {
            let (a, b) = (self.members[i].traits, self.members[j].traits);
            if i != j
                && let Ok(b) = bite(&a, &b, &self.hab)
            {
                self.bite[i][j] = b.ease;
            }
            if i != j {
                let (a, b) = (self.members[j].traits, self.members[i].traits);
                if let Ok(b) = bite(&a, &b, &self.hab) {
                    self.bite[j][i] = b.ease;
                }
            }
        }
        self.base.push(base_ease(&t, &self.hab));
        self.carrion.push(carrion_ease(&t));
        i
    }

    /// Whether kind `i` has anything at all it could eat, ignoring who is
    /// alive.
    pub fn has_food(&self, i: usize) -> bool {
        self.base[i].iter().any(|e| *e > 0)
            || self.carrion[i] > 0
            || self.bite[i].iter().any(|e| *e >= EDGE)
    }

    /// The first season's heads: each kind starts eating an equal share of
    /// what the place offers, and no fewer than three times its minimum.
    pub fn start(&self, seed: u64) -> State {
        let total: i64 = self.supply.food.iter().sum();
        let share = total / (self.members.len() as i64 * 4).max(1);
        State {
            n: self
                .members
                .iter()
                .map(|m| {
                    if m.traits.cell.feeding == Feeding::Hunt {
                        // Hunters arrive later ([`Plan::arrive`]): the prey
                        // is there first.
                        0
                    } else {
                        (share * SCALE / m.traits.need).max(m.traits.nmin * 3 * SCALE)
                    }
                })
                .collect(),
            carrion: self.supply.stock,
            rng: Rng::new(seed),
        }
    }

    /// **One season.** Everybody eats in turn -- the base foods by their
    /// share of the demand, the hunters from what is there to take, the
    /// scavengers from what lies dead -- and then births and deaths are
    /// settled. `weather` is the season's richness, thousandths. Returns
    /// each kind's account.
    pub fn season(&self, st: &mut State, weather: i64) -> Vec<Tally> {
        let k = self.members.len();
        let mut tal = vec![Tally::default(); k];
        let alive: Vec<bool> = (0..k).map(|i| st.n[i] > 0).collect();
        for i in 0..k {
            if alive[i] {
                tal[i].demand = st.n[i] * self.members[i].traits.need / SCALE;
            }
        }
        // 1. The base foods: each food is divided between the body sizes
        // that eat it (a size spectrum: every size band gets the same share,
        // so a place does not belong to whichever kind is hungriest), and
        // within a band by demand and ease; what one does not take (it is
        // full) is shared again, once.
        for s in 0..FOODS {
            let pool = self.supply.food[s] * weather / 1000;
            self.share_out(pool, &alive, &mut tal, |i| self.base[i][s]);
        }
        // 2. The hunters take what is there: of what they still want,
        // a share by ease and what there is to take, saturating, and no
        // prey is taken past three quarters of what can be reached.
        let reach: Vec<i64> = (0..k)
            .map(|j| {
                if alive[j] {
                    let t = &self.members[j].traits;
                    st.n[j] * (1000 - t.refuge) / 1000 * (t.mass / 2) / SCALE
                } else {
                    0
                }
            })
            .collect();
        let mut attempts: Vec<(usize, usize, i64)> = Vec::new();
        let mut asked = vec![0i64; k];
        for i in 0..k {
            if !alive[i] || self.members[i].traits.cell.feeding != Feeding::Hunt {
                continue;
            }
            let want = (tal[i].demand - tal[i].got).max(0);
            if want == 0 {
                continue;
            }
            let weights: Vec<i64> = (0..k)
                .map(|j| {
                    if self.bite[i][j] >= EDGE {
                        reach[j] * self.bite[i][j] / 1000
                    } else {
                        0
                    }
                })
                .collect();
            let sum: i64 = weights.iter().sum();
            if sum == 0 {
                continue;
            }
            // Saturating: a third of its want is the half-way point.
            let half = (want / 3).max(1);
            for j in 0..k {
                if weights[j] > 0 {
                    let a = (want as i128 * weights[j] as i128 / (sum + half) as i128) as i64;
                    attempts.push((i, j, a));
                    asked[j] += a;
                }
            }
        }
        let mut killed_e = vec![0i64; k];
        for (i, j, a) in attempts {
            let cap = reach[j] / 4;
            let got = if asked[j] > cap && asked[j] > 0 {
                (a as i128 * cap as i128 / asked[j] as i128) as i64
            } else {
                a
            };
            tal[i].got += got;
            killed_e[j] += got;
        }
        // 3. The dead: what lies about, shared among the scavengers by size.
        let pool = st.carrion + self.supply.trickle * weather / 1000;
        let before: i64 = tal.iter().map(|t| t.got).sum();
        self.share_out(pool, &alive, &mut tal, |i| self.carrion[i]);
        let eaten_c: i64 = tal.iter().map(|t| t.got).sum::<i64>() - before;
        // 4. Births and deaths.
        let mut dead_e = 0;
        for i in 0..k {
            if !alive[i] {
                continue;
            }
            let t = &self.members[i].traits;
            let n = st.n[i];
            let f = (tal[i].got * 1000 / tal[i].demand.max(1)).min(1000);
            // Breeding wants a body fed beyond a half.
            let b = n * t.growth / 1000 * ((f - 500) * 2).clamp(0, 1000) / 1000;
            let starve = n * (1000 - f) / 1000 * 350 / 1000;
            let aged = n * t.natural / 1000;
            let eaten = if t.mass > 1 {
                (killed_e[i] * SCALE / (t.mass / 2).max(1)).min(n)
            } else {
                0
            };
            tal[i].born = b;
            tal[i].starved = starve;
            tal[i].aged = aged;
            tal[i].eaten = eaten;
            let lost = (starve + aged + eaten).min(n);
            // Whoever died of starving or of age lies there; so does what
            // a hunter left of its kill.
            dead_e += (starve + aged) * (t.mass / 2) / SCALE + killed_e[i];
            st.n[i] = n + b - lost;
            if st.n[i] < t.nmin * SCALE {
                st.n[i] = 0;
            }
        }
        // Carrion rots by half a season, less what was eaten.
        st.carrion =
            (st.carrion + self.supply.trickle * weather / 1000 - eaten_c).max(0) / 2 + dead_e;
        tal
    }

    /// Share a pool of food among the living kinds that can eat it
    /// (`ease` thousandths): by size band first, equally, then by what each
    /// still wants times its ease. Two passes, so what a full kind leaves
    /// goes to the rest of its band.
    fn share_out(&self, pool: i64, alive: &[bool], tal: &mut [Tally], ease: impl Fn(usize) -> i64) {
        let k = self.members.len();
        let mut bands = [false; 5];
        for i in 0..k {
            if alive[i] && ease(i) > 0 {
                bands[self.members[i].traits.cell.band as usize] = true;
            }
        }
        let nb = bands.iter().filter(|b| **b).count() as i64;
        if nb == 0 {
            return;
        }
        for (b, present) in bands.iter().enumerate() {
            if !present {
                continue;
            }
            let mut left = pool / nb;
            for _pass in 0..2 {
                let w: Vec<i64> = (0..k)
                    .map(|i| {
                        if alive[i] && self.members[i].traits.cell.band as usize == b && ease(i) > 0
                        {
                            (tal[i].demand - tal[i].got).max(0) * ease(i) / 1000
                        } else {
                            0
                        }
                    })
                    .collect();
                let sum: i64 = w.iter().sum();
                if sum == 0 || left == 0 {
                    break;
                }
                let mut used = 0;
                for i in 0..k {
                    if w[i] == 0 {
                        continue;
                    }
                    let share = (left as i128 * w[i] as i128 / sum as i128) as i64;
                    let take = share.min(tal[i].demand - tal[i].got);
                    tal[i].got += take;
                    used += take;
                }
                left -= used;
            }
        }
    }

    /// The richness of a season: a fifth either way about the mean, from the
    /// run's own seed.
    fn weather(rng: &mut Rng) -> i64 {
        800 + ((rng.unit().raw() as i64 * 400) >> 16)
    }

    /// Run `seasons` from `st`, adding each season's account to `w` from
    /// season `from`. Returns the kinds that fell below their minimum, with
    /// the season and the account they fell on.
    pub fn advance(
        &self,
        st: &mut State,
        seasons: usize,
        start: usize,
        w: &mut [Window],
        from: usize,
    ) -> Vec<(usize, usize, Tally)> {
        let mut gone = Vec::new();
        for s in 0..seasons {
            let weather = Self::weather(&mut st.rng);
            let before: Vec<bool> = st.n.iter().map(|n| *n > 0).collect();
            let tal = self.season(st, weather);
            for i in 0..st.n.len() {
                if before[i] && st.n[i] == 0 {
                    gone.push((i, start + s, tal[i]));
                }
                if start + s >= from {
                    let c = &mut w[i];
                    let heads = st.n[i] * 1000 / SCALE;
                    c.sum += heads;
                    c.seasons += 1;
                    c.min = if c.seasons == 1 {
                        heads
                    } else {
                        c.min.min(heads)
                    };
                    c.max = c.max.max(heads);
                    c.eaten += tal[i].eaten;
                    c.starved += tal[i].starved;
                    c.aged += tal[i].aged;
                    c.born += tal[i].born;
                }
            }
        }
        gone
    }

    /// **Why kind `i` died**, from the account of the season it fell and
    /// the state it fell in.
    pub fn cause_of(&self, i: usize, st: &State, tal: &Tally) -> Cause {
        if !self.has_food(i) {
            return Cause::NothingToEat;
        }
        if tal.eaten > tal.starved + tal.aged {
            let mut by: Vec<(i64, usize)> = (0..self.members.len())
                .filter(|&p| self.bite[p][i] >= EDGE && st.n[p] > 0)
                .map(|p| (self.bite[p][i] * st.n[p] / SCALE, p))
                .collect();
            by.sort_by(|a, b| b.cmp(a));
            return Cause::Eaten(by.iter().take(3).map(|x| x.1).collect());
        }
        // Starved. Is what it ate gone?
        let k = self.members.len();
        let prey: Vec<usize> = (0..k).filter(|&j| self.bite[i][j] >= EDGE).collect();
        let eats_base = self.base[i].iter().any(|e| *e > 0);
        let eats_carrion = self.carrion[i] > 0;
        if !eats_base && !eats_carrion && !prey.is_empty() && prey.iter().all(|&j| st.n[j] == 0) {
            return Cause::FoodGone(prey);
        }
        // Is its size class's share of what it eats too thin to feed even a
        // pair? (The base foods are shared out by size band.)
        if eats_base {
            let mut share = 0;
            for f in 0..FOODS {
                if self.base[i][f] > 0 {
                    let mut bands = [false; 5];
                    for j in 0..k {
                        if (st.n[j] > 0 || j == i) && self.base[j][f] > 0 {
                            bands[self.members[j].traits.cell.band as usize] = true;
                        }
                    }
                    let nb = bands.iter().filter(|b| **b).count().max(1) as i64;
                    share += self.supply.food[f] / nb * self.base[i][f] / 1000;
                }
            }
            if share < self.members[i].traits.need * self.members[i].traits.nmin {
                return Cause::TooThin;
            }
        }
        // A rival on the same food that is better fed (most of its need).
        let mut rival: Option<(i64, usize)> = None;
        for j in 0..k {
            if j == i || st.n[j] == 0 {
                continue;
            }
            let shares = (0..FOODS).any(|s| self.base[i][s] > 0 && self.base[j][s] > 0)
                || (eats_carrion && self.carrion[j] > 0);
            if shares {
                let d = st.n[j] * self.members[j].traits.need / SCALE;
                if rival.is_none_or(|(b, _)| d > b) {
                    rival = Some((d, j));
                }
            }
        }
        match rival {
            Some((_, j)) => Cause::Crowded(j),
            None => Cause::TooThin,
        }
    }

    /// **Which kinds die out anyway** over the next `trial` seasons, with no
    /// newcomer: a web is not at rest when a kind is added to it, and a kind
    /// already on its way out is not the newcomer's doing.
    pub fn control(&self, st: &State, trial: usize) -> Vec<bool> {
        let mut st = st.clone();
        while st.n.len() < self.members.len() {
            st.n.push(0);
        }
        let mut w = vec![Window::default(); self.members.len()];
        self.advance(&mut st, trial, 0, &mut w, usize::MAX);
        st.n.iter().map(|n| *n == 0).collect()
    }

    /// **Whether a kind added now could live**: the web as it stands, with
    /// the candidate in it as three times its minimum, run on `trial`
    /// seasons; true if it is above twice its minimum at the end and has not
    /// been the end of any kind the web would have kept without it
    /// (`control`, from [`Model::control`]).
    pub fn viable(&self, st: &State, candidate: usize, trial: usize, control: &[bool]) -> bool {
        let mut st = st.clone();
        let t = &self.members[candidate].traits;
        while st.n.len() < self.members.len() {
            st.n.push(0);
        }
        st.n[candidate] = t.nmin * 3 * SCALE;
        let mut w = vec![Window::default(); self.members.len()];
        self.advance(&mut st, trial, 0, &mut w, usize::MAX);
        st.n[candidate] >= t.nmin * 2 * SCALE
            && (0..st.n.len())
                .filter(|&i| i != candidate)
                .all(|i| st.n[i] > 0 || control.get(i).copied().unwrap_or(true))
    }

    /// **Run the model**: seed the web, run the seasons, and as kinds die out
    /// before [`Plan::refill_until`] replace them with mutants of the
    /// survivors, up to [`Plan::cap`] in all. `survivors_of` is told what
    /// every kind alive needs to be kept clear of (the genomes of the
    /// kept), so a mutant is not a copy of one of them.
    pub fn run(mut self, plan: &Plan) -> Report {
        let mut st = self.start(plan.seed);
        let mut replacements: Vec<Replacement> = Vec::new();
        let mut season = 0;
        let mut breed_rng = Rng::new(plan.seed ^ 0xec01_0000_0001);
        // Seasons run in short legs so a die-off is met when it happens.
        let mut w = vec![Window::default(); self.members.len()];
        let from = plan.seasons - plan.window;
        let mut pending: Vec<usize> = Vec::new();
        let mut failures: Vec<(usize, Gates)> = Vec::new();
        while season < plan.seasons {
            if season == plan.arrive {
                for (i, m) in self.members.iter().enumerate() {
                    if m.traits.cell.feeding == Feeding::Hunt && st.n[i] == 0 {
                        st.n[i] = m.traits.nmin * 3 * SCALE;
                    }
                }
            }
            let gone = self.advance(&mut st, 1, season, &mut w, from);
            season += 1;
            for (i, at, tal) in gone {
                // `st` is already after the season: the account is the
                // season's, and the rivals and predators are still there.
                let cause = self.cause_of(i, &st, &tal);
                self.members[i].died = Some((at, cause));
                pending.push(i);
            }
            if season >= plan.settle && season < plan.refill_until && !pending.is_empty() {
                let dead = pending.remove(0);
                if replacements.len() < plan.cap {
                    match self.refill(&mut st, dead, season, plan, &mut breed_rng) {
                        Ok(r) => {
                            replacements.push(r);
                            w.push(Window::default());
                        }
                        Err(g) => failures.push((dead, g)),
                    }
                }
            }
        }
        // A window is the last `window` seasons; a kind added later has fewer
        // seasons in it, which the mean is over.
        let window = w;
        Report {
            model: self,
            state: st,
            window,
            replacements,
            failures,
            seasons: plan.seasons,
        }
    }

    /// **A mutant of a survivor to take a dead kind's place**, or none if
    /// the tries ran out. Survivors are the parents, drawn by how many of
    /// them there are; a child is a mutation of one (one to three rounds),
    /// or a cross with another survivor, at [`RATES`]. It must pass
    /// every cheap gate -- presentable, coherent ([`PLAUSIBLE_FLOOR`]),
    /// room to fly, [`MIN_APART`] and [`MIN_SILHOUETTE`] from every kept
    /// kind -- and must live in the web as it stands ([`Model::viable`]); of
    /// those, the first to also build within the builder's caps and score
    /// [`KEEP_FLOOR`] in the place is taken.
    fn refill(
        &mut self,
        st: &mut State,
        dead: usize,
        at: usize,
        plan: &Plan,
        rng: &mut Rng,
    ) -> Result<Replacement, Gates> {
        let mut gates = Gates::default();
        let alive: Vec<usize> = (0..self.members.len()).filter(|&i| st.n[i] > 0).collect();
        if alive.is_empty() {
            return Err(gates);
        }
        let kept: Vec<(Shape, Silhouette)> = alive
            .iter()
            .map(|&i| {
                (
                    Shape::of(&self.members[i].genome),
                    Silhouette::of_plan(&self.members[i].genome),
                )
            })
            .collect();
        let mut seen: Vec<u64> = self
            .members
            .iter()
            .map(|m| m.genome.fingerprint())
            .collect();
        let control = self.control(st, plan.trial);
        for _ in 0..plan.tries {
            gates.tried += 1;
            // A parent: any survivor, as likely as any other (a kind
            // mutates, not a head).
            let parent = alive[rng.below(alive.len())];
            let a = self.members[parent].genome;
            let (g, how) = match rng.below(3) {
                0 => {
                    let mut g = a;
                    for _ in 0..1 + rng.below(3) {
                        g = cross::mutate(&g, &RATES, rng).genome;
                    }
                    (g, "mutation".to_string())
                }
                1 => {
                    // The search's own jump of size, then a mutation: size
                    // moves slowly by itself, and a size band is a jump.
                    let mut g = a;
                    g.sliders
                        .set(super::Slider::Size, rng.unit().mul(fx(7, 10)));
                    (
                        cross::mutate(&g, &RATES, rng).genome,
                        "mutation, at a new size".to_string(),
                    )
                }
                _ => {
                    let other = alive[rng.below(alive.len())];
                    let b = self.members[other].genome;
                    (
                        cross::breed(&a, &b, &RATES, rng).genome,
                        format!("cross with kind {other}"),
                    )
                }
            };
            let mut g = g;
            super::plan::repair(&mut g);
            let fp = g.fingerprint();
            if seen.contains(&fp) {
                gates.copies += 1;
                continue;
            }
            seen.push(fp);
            if !habitat::presentable(&g)
                || habitat::plausible(&g) < PLAUSIBLE_FLOOR
                || !habitat::room_to_fly(&g, &self.hab)
            {
                gates.cheap += 1;
                continue;
            }
            let (sh, sil) = (Shape::of(&g), Silhouette::of_plan(&g));
            if kept.iter().any(|(k, ks)| {
                shape::distance(&sh, k) < MIN_APART
                    || shape::silhouette_distance(&sil, ks) < MIN_SILHOUETTE
            }) {
                gates.near += 1;
                continue;
            }
            // Can it live here? Add it, trial it, and take it back out if
            // not (the web grows by one row and one column either way, so
            // it is kept and dropped by length).
            let i = self.add(g, None, Some(parent), at);
            if !self.viable(st, i, plan.trial, &control) {
                gates.trial += 1;
                self.drop_last();
                continue;
            }
            // The dear gate.
            let Some(score) = habitat::score(&g, &self.hab) else {
                gates.dear += 1;
                self.drop_last();
                continue;
            };
            if score.total < KEEP_FLOOR {
                gates.dear += 1;
                self.drop_last();
                continue;
            }
            st.n.push(self.members[i].traits.nmin * 3 * SCALE);
            return Ok(Replacement {
                season: at,
                replaces: dead,
                member: i,
                parent,
                how,
                gates,
                score: score.total,
            });
        }
        Err(gates)
    }

    fn drop_last(&mut self) {
        self.members.pop();
        self.bite.pop();
        for r in self.bite.iter_mut() {
            r.pop();
        }
        self.base.pop();
        self.carrion.pop();
    }
}

/// **A web that has settled, to ask of a kind whether it could join it**
/// (`search::underfall_that_lives`): the kinds, run to their settled state
/// as [`Model::run`] runs them (the hunters arriving at [`Plan::arrive`]),
/// and the kinds the web would lose anyway ([`Model::control`]). A newcomer is
/// asked the mutants' own question ([`Model::viable`]): does it hold above
/// twice its minimum over [`Plan::trial`] seasons and end no kind that would
/// have lived without it.
pub struct Web {
    model: Model,
    st: State,
    control: Vec<bool>,
    seasons: usize,
}

/// How long a newcomer is trialled for in a [`Web`], and how long the web is
/// settled first: longer than a mutant's ([`Plan::trial`]), because a kind
/// that ends another does so seasons later than the first generations.
pub const WEB_TRIAL: usize = 300;
pub const WEB_SETTLE: usize = 100;

impl Web {
    /// The web of these kinds in a place, settled for [`WEB_SETTLE`]
    /// seasons.
    pub fn settled(place: usize, kinds: &[Genome]) -> Web {
        let rows: Vec<(usize, Genome)> = kinds.iter().copied().enumerate().collect();
        let model = Model::new(place, &rows);
        let mut st = model.start(PLAN.seed);
        let mut w = vec![Window::default(); model.members.len()];
        model.advance(&mut st, PLAN.arrive, 0, &mut w, usize::MAX);
        for (i, m) in model.members.iter().enumerate() {
            if m.traits.cell.feeding == Feeding::Hunt && st.n[i] == 0 {
                st.n[i] = m.traits.nmin * 3 * SCALE;
            }
        }
        model.advance(
            &mut st,
            WEB_SETTLE - PLAN.arrive,
            PLAN.arrive,
            &mut w,
            usize::MAX,
        );
        let control = model.control(&st, WEB_TRIAL);
        Web {
            model,
            st,
            control,
            seasons: WEB_SETTLE,
        }
    }

    /// Whether this kind could live in the web as it stands. With `harm` the
    /// web is let suffer for it: the kind itself must hold, and the kinds it
    /// ends are for the next round of the re-stocking to find.
    pub fn admits(&mut self, g: &Genome, harm: bool) -> bool {
        let i = self.model.add(*g, None, None, self.seasons);
        let ok = if harm {
            let mut st = self.st.clone();
            let t = self.model.members[i].traits;
            while st.n.len() < self.model.members.len() {
                st.n.push(0);
            }
            st.n[i] = t.nmin * 3 * SCALE;
            let mut w = vec![Window::default(); self.model.members.len()];
            self.model
                .advance(&mut st, WEB_TRIAL, 0, &mut w, usize::MAX);
            st.n[i] >= t.nmin * 2 * SCALE
        } else {
            self.model.viable(&self.st, i, WEB_TRIAL, &self.control)
        };
        self.model.drop_last();
        ok
    }
}

impl Report {
    /// The settled head count of kind `i`: its mean over the window it was
    /// in, or nought if it is gone.
    pub fn settled(&self, i: usize) -> i64 {
        let w = &self.window[i];
        if self.state.n[i] == 0 || w.seasons == 0 {
            0
        } else {
            w.sum / w.seasons / 1000
        }
    }

    /// Whether kind `i` is alive at the end.
    pub fn lives(&self, i: usize) -> bool {
        self.state.n[i] > 0
    }
}

impl Model {
    /// A kind in words, for the report: `U07 medium/hunt/ambush`, or
    /// `U31 (mutant) ...`.
    pub fn name(&self, i: usize) -> String {
        format!(
            "{}{:02}{} {}",
            if self.place == 0 { "U" } else { "W" },
            i,
            if self.members[i].row.is_none() {
                "m"
            } else {
                ""
            },
            self.members[i].traits.cell.name()
        )
    }

    /// A die-off's cause, in words.
    pub fn cause_words(&self, c: &Cause) -> String {
        let list = |v: &[usize]| {
            let names: Vec<String> = v.iter().take(3).map(|&j| self.name(j)).collect();
            let more = if v.len() > 3 {
                format!(" and {} more", v.len() - 3)
            } else {
                String::new()
            };
            format!("{}{}", names.join(", "), more)
        };
        match c {
            Cause::NothingToEat => "nothing here is food to it".to_string(),
            Cause::FoodGone(v) => format!("its prey died out ({})", list(v)),
            Cause::Crowded(j) => format!("crowded off its food by {}", self.name(*j)),
            Cause::TooThin => "its size class is given too little to feed even a pair".to_string(),
            Cause::Eaten(v) => format!("eaten out by {}", list(v)),
        }
    }
}
