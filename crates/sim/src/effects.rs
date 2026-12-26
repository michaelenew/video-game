//! Things a move leaves behind.
//!
//! Until now every attack was an instant: a hitbox that existed for a few
//! frames and was gone. Two classes are built on the opposite idea — a fire
//! pillar that grows where you put it, a drain field that punishes standing
//! still. Those need to outlive the move that made them.
//!
//! **The Elementalist's structures are not in here**, and that is deliberate.
//! They are a cap-of-three resource owned by her mechanic, with no clock. Being
//! in this array gave them a lifetime and a second list to disagree with, and
//! the result was that her special silently stopped working ten seconds after
//! she pressed the button that enables it.
//!
//! **A fixed array, not a `Vec`.** Effects are simulation state, so they are
//! snapshotted and restored on every rollback; a heap allocation per frame of
//! re-simulation would be the most expensive thing in the tick. A hard cap also
//! makes "what happens when you spam it" a decision rather than an emergent
//! property: the oldest goes.
//!
//! ## Movement is a function of age, never a velocity
//!
//! Two of the five travel — a blade thrown out and caught again, four arms that
//! open into a cone and close to a point. A third, the fire tornado, travels in
//! a straight line rather than a curve, and still carries no velocity: where it
//! is is `pos` plus `dir` times `tornado_speed` times `age`, which is a formula
//! rather than a memory. None of the three carries a velocity. Where they are
//! is worked out from `age` every frame, so the whole flight is a pure function
//! of the frame the effect was cast on plus the frame it is now, and a rollback
//! that re-simulates the middle of a flight reproduces it exactly rather than
//! re-integrating it and landing somewhere near.

use crate::DT;
use crate::arena::Terrain;
use crate::bits::{Bits, words_for};
use crate::class::Class;
use crate::fixed::Fx;
use crate::math::V3;
use crate::monster::MAX_MONSTERS;
use crate::moves::Move;
use crate::state::MAX_PLAYERS;
use crate::tuning as t;

/// How many effects can stand in the world at once.
///
/// **A hundred and twenty-eight**, since four fighters (2026-10-14). It was
/// twelve, sized for two: the Blood mage's `pool_cap` pools, a mirror match
/// keeping two of her, and a blade, a Grasp and a spike beside each. Four
/// fighters is four of everything, and a full slot table drops the newest
/// thing cast -- an ability that silently does nothing -- so the pool is now
/// sized for spectacle rather than for the worst case anyone had counted.
/// Every slot costs snapshot bytes (an empty one is its `Option` tag) and the
/// hash skips the empty ones; the drink mask below is what bounds it at 128.
///
/// **Thirty-two a fighter, for a fight's four** (`state::POOLED_FOR`): a
/// hundred and twenty-eight, what four fighters' worth of spectacle measured
/// out at. It grew with the seats until they went to eight (2026-10-26),
/// when it would have been half the snapshot for slots mostly empty. A slot
/// is named in sixteen bits wherever it is kept (`state::Player::blinked`).
///
/// **Twenty-four a fighter, ninety-six** (2026-12-16, the Systems fleet): the
/// measured peak across every class and creature is 44
/// (`hunt/tests/effects_headroom.rs`, `-- --ignored --nocapture`), so 96 leaves
/// 52 and frees 2,816 B of `World` for the Novice's kit. `POOLED_FOR` is left
/// alone: it also sizes debris, gusts and bolts.
pub const MAX_EFFECTS: usize = 24 * crate::state::POOLED_FOR;

/// The slot a [`EffectKind::Burst`] carries when it is **Apotheosis** -- the
/// nova that bursts from the Dual mage the frame she ascends, which no move
/// throws. Past the end of every class's table, so it can never be a move.
pub const APOTHEOSIS: u8 = u8::MAX;

/// The most places one [`EffectKind::Burst`] hits at once: Judgement's outer
/// columns. See [`Effect::burst_at`].
pub const BURST_CENTRES: usize = 8;

/// Every effect standing in the world. Named so that the one bundle
/// `crate::aim` traces against can be written down without repeating the
/// array's shape at every call site.
pub type Effects = [Option<Effect>; MAX_EFFECTS];

/// Everything an effect can hit: every fighter, and the creature.
///
/// The creature gets a slot of its own rather than being squeezed in beside the
/// fighters because it is not one — it has parts, a hide and a poise bar. What
/// this index is for is only the bookkeeping of *what has already been hit*,
/// which is the same question for all three.
pub const VICTIMS: usize = MAX_PLAYERS + 1;
/// Where the creature sits in that numbering: the first creature's slot.
pub const QUARRY_VICTIM: usize = MAX_PLAYERS;

/// Where a creature in a given slot of `World::monsters` sits in that
/// numbering. The first is [`QUARRY_VICTIM`]; the second has its own bits
/// above everything the first three victims use -- see `Effect::bit`, which
/// keeps the first creature's bits exactly where they were before there could
/// be two, so a one-creature hunt remembers what it hit bit for bit as it did.
pub const fn quarry_victim(slot: usize) -> usize {
    QUARRY_VICTIM + slot
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EffectKind {
    /// Elementalist. Narrow and short at first, then grows: a wide, punishing
    /// base and a taller column above it.
    FirePillar,
    /// Elementalist. What a fire pillar becomes when Cataclysm passes through
    /// it instead of just charging the shot: the same two volumes -- see
    /// [`Effect::pillar_volumes`] -- cut loose from the ground they grew out
    /// of and sent racing along the line Cataclysm was aimed, pulling in
    /// anyone they pass over.
    ///
    /// **Not a new hitbox.** A pillar already standing is destroyed and a
    /// tornado spawned in its place once, back when Cataclysm was first
    /// built; this reuses the exact same `Effect` slot and the exact same
    /// two-volume shape instead, because the pillar's own hitbox is what a
    /// tornado wants to be, moving. See [`Effect::tornado_pos`] for the
    /// motion.
    FireTornado,
    /// Blood mage. A spike standing in a field that drains and slows anyone
    /// inside it, and feeds a share of what it drains back to the caster.
    BlackSpike,
    /// Blood mage. The auto: a blade thrown a fixed distance and caught again,
    /// cutting on both passes and bringing the blood home with it.
    Bloodletter,
    /// Blood mage. Four arms thrown out in a cone that arc back inward to meet
    /// at the far end. Caught by all four and you are rooted.
    Grasp,
    /// Blood mage. A bolt straight out along the crosshair, spent on the first
    /// body it reaches: a cut, and a **bleed** -- see `state::Player::bleeding`
    /// -- whose every tick spills a pool under the victim wherever they have
    /// got to. The easier thing to land in a kit where everything can miss,
    /// and what marks somebody as the target: a trail of pools behind them is
    /// a spike's chain pointed at them.
    Haemorrhage,
    /// Shadow Reaver. Six blades that erupt from the shadow along curving
    /// paths, hang at full extension, and then chase the shadow home -- cutting
    /// on the way out and again on the way back.
    ///
    /// The one effect whose centre **moves**, and it is the point of the
    /// ability rather than a detail: recall the shadow with the blades out and
    /// the twelve of them drag across the arena after it. See [`Effect::lotus_at`].
    GuillotineLotus,
    /// Dual mage, light Lance. What detonates where the line ran out.
    ///
    /// The line that carried it is the move's own hitbox and is a poke; this is
    /// the ability. That is what makes the light form a thing you aim **past**
    /// somebody: the damage is at the far end of the throw, so landing it means
    /// picking a point behind them rather than on them.
    LanceBurst,
    /// Dual mage, dark Lance. A line thrown along the crosshair that catches
    /// the first body it crosses and then **holds on**.
    ///
    /// Two effects in one lifetime, and the second is the ability. For the
    /// move's own active frames it is a line looking for something; once it has
    /// something it is a leash, draining what it caught every tick and parting
    /// the moment the two of them get further apart than
    /// `tuning::tether_leash`. A tether that held at any range would be a
    /// ranged tool on a melee kit; breaking on distance is what keeps her
    /// standing next to the thing she is draining.
    Tether,
    /// Dual mage, Judgement. The wide, low-damage ground the strike leaves
    /// behind it.
    ///
    /// Two halves pointing opposite ways, which is why it is one effect rather
    /// than two: it burns anybody standing in it, and it makes *her* fast while
    /// she is in it. So a Judgement thrown at somebody's feet is also a
    /// Judgement thrown at her own next few seconds, and how long either half
    /// lasts is how far out on the bar she was when she threw it.
    JudgementField,
    /// The other fighter's blood, pooled on the floor where the Blood mage cut
    /// them.
    ///
    /// **The class's object**, and the one effect in the game nothing casts:
    /// every hit she lands spills one under the point of contact, with a
    /// volume equal to the damage dealt (`banked`), and the only heal she has
    /// is putting a move through it -- see `state::World::drink`. It drains at
    /// a fixed volume a second so a big pool outlives a small one, merges
    /// with a pool it lands on, and is capped per owner at `pool_cap`. A slab
    /// on the floor, drawn at exactly the disc it is tested at; nothing
    /// collides with it, and standing in one is the point.
    /// See `docs/design/blood-mage.md` §"Essence pools".
    Pool,
    /// Elementalist. A cloud of sparks hanging where a Cinder spray burst --
    /// or a low burning patch, when it burst on the floor.
    ///
    /// **Fire in the air.** The one effect in the game with no foot on the
    /// ground: `pos` is its centre and `reach` is its radius, and it is tested
    /// and drawn as that ball. It burns on a tick like a pillar, far more
    /// gently; what it is *for* is that an Air bolt or a Gale flown through it
    /// comes out lit, and a stone standing in it catches. It is also what a
    /// lit shot leaves where it lands, at a smaller radius -- the small
    /// explosion. See `crate::gust` and `docs/design/elementalist-v2.md`.
    Embers,
    /// Elementalist. **Rough terrain**: the scar a Fissure's crack leaves,
    /// and the broken ground where a stone was broken through. A line on the
    /// floor -- `pos` is one end, `dir` the way it runs and `reach` its
    /// length -- that slows whoever crosses it, at `tuning::rough_width`
    /// either side. No damage: it is the setup the Strike wants, somebody who
    /// cannot leave the footprint in time.
    Rough,
    /// Elementalist. **Updraft**: a column of air standing where she cast it,
    /// `reach` wide, that blows for its life. Everything in it goes up -- a
    /// body once, a stone once -- each by its own weight. Her own lift is the
    /// move's `self_lift`; the column is what catches everybody else and what
    /// is drawn.
    Updraft,
    /// Elementalist. **Downdraft**: the same column drawn falling, and it
    /// **follows her**: `pos` is her feet, live, for as long as it blows.
    /// Airborne bodies and lofted stones in it are driven down; a standing
    /// stone is pressed into the floor and leaves rough terrain. Landing while
    /// it blows is the burst -- see `state::World::land_the_draft`.
    Downdraft,
    /// Elementalist. The air breaking outward from her feet when she lands a
    /// Downdraft over plain ground: everyone nearby shoved away, no damage.
    /// The shove is on its first frame; the rest of its short life is what is
    /// drawn.
    AirRing,
    /// Elementalist. A ring of fire racing outward from where she landed a
    /// Downdraft into fire, at `tuning::fire_ring_speed` out to `reach`. It
    /// consumed the fire it came from. Each body it passes takes one hit and
    /// a small shove outward: a lingering area concentrated into an instant,
    /// which is the Strike's idea done with her body.
    FireRing,
    /// Elementalist. **Quake**: a patch of floor that shakes for its life --
    /// anyone moving through it staggers, once; anyone standing still is fine,
    /// which is what makes it a read -- and then **erupts** as it expires:
    /// damage to everyone in it, and a stone raised at its centre for the
    /// caster. Placed at the crosshair by Quake and on her own feet by Tremor,
    /// where the stone comes up under her and takes her with it. See
    /// `state::World::pay_out`.
    Quake,
    /// Elementalist. **The Air ball**: a ball of spinning air on the floor.
    /// `pos` is the point on the floor under its middle and `reach` is its
    /// radius *now*, so the hit test and the drawing read one number.
    ///
    /// Two lives. **Raised**, `dir` is zero: it sits where the crosshair put
    /// it and grows for as long as she holds the button. **Sent**, `dir` is
    /// the flat way it rolls: it travels along the floor and shrinks at a
    /// steady rate, slowing as it goes, until it is gone -- so how far it gets
    /// is read off how big it is. Anything standing in it rolls with it, her
    /// included; a body that jumps inside it leaves with its speed. It hurts
    /// nobody. See `state::World::roll_the_balls`.
    AirBall,
    /// Elementalist. **The Fire carpet**: a strip of fire laid out in the air
    /// along her look. `pos` is its near end, `dir` the way it runs (pitch
    /// and all) and `reach` its length; its half-width is the move's radius.
    /// Tested as a capsule along that line, which is the volume a shot flies
    /// down and an Updraft's column reaches into. Fire, so a shot through it
    /// is lit; and a Thermal off it throws her along `dir`.
    FireCarpet,
    /// Elementalist. **The Fire fountain's wash**: the burst at her feet as
    /// she leaves the floor, and then a standing wash of fire where she took
    /// off. `pos` is its foot and `reach` its radius. Its first
    /// `tuning::fountain_burst` frames are the move's own hit, once per body;
    /// after that it burns on the tick like any fire on the floor.
    Fountain,
    /// Blood mage. **The Blood nova's burst**: a sphere of her blood round
    /// where she stood, `reach` across, sized by how long she held it. It hurts
    /// and throws off whoever is inside it on its first frame, and the rest of
    /// its short life is what is drawn. See `state::World::burst_the_nova`.
    Nova,
    /// Blood mage. **The Nail**: a long black spike thrown along her aim,
    /// spent on the first body it reaches. Somebody in the air is **pinned**
    /// there; somebody on the floor is only hit.
    Nail,
    /// Dual mage, twilight. **Binary's twin stars** (2026-10-12): one dark
    /// and one light, wound round her at arm's length for `binary, orbits
    /// for`, following her. Each strikes whatever it passes through, a body
    /// at most once every `binary, strikes a body every` per star: the dark
    /// star curses, the light star purges. `home` is her middle, refreshed
    /// every frame. See `docs/design/exploration/0015_dual_mage_spellbook.md`.
    Stars,
    /// Dual mage, dark. **The Abyss**: a black sun on the floor. Whoever is
    /// under it is pinned, ticks, drains back to her, and gains a curse stack
    /// every `abyss, curses every`; when it ends it collapses in one last blow.
    /// Its size grows along her Dark bar on the majors' curve.
    Abyss,
    /// Dual mage. **A burst**: one frame of hitting in a disc, then a short
    /// life that is only the picture of it. The arrival of a Shadowstep, the
    /// flash Phase leaves, Judgement's outer columns (`banked` is how many,
    /// `reach` the radius of each), and Apotheosis. Which one it is is its
    /// `slot` -- [`APOTHEOSIS`] for the last, which no move throws.
    Burst,
    /// Dual mage, light. **A sigil** (2026-10-12): a disc of consecrated
    /// ground, `reach` across, written by Smite, Descent and Sanctuary. While
    /// she stands in her own she is **warded**, and anybody else standing in
    /// it burns on the curse's tick. Judgement's field is the great sigil and
    /// does the same.
    Sigil,
    /// Shadow Reaver, the Whirl (2026-10-10). Blades spinning round the
    /// shadow, wherever it is, live -- like the lotus, it **follows the
    /// mechanic**. A ball of `reach` round its middle that cuts every body in
    /// it once every `tuning::whirl_every` frames, for `tuning::whirl_lasts`
    /// after the flight out. One per Reaver: pressed again, it starts over
    /// (2026-10-12). Its first cut on a body marks it.
    ShadowWhirl,
    /// Shadow Reaver, **the burst** (2026-10-12): blades thrown round her as
    /// she collects her shadow -- the dash's arrival, standing on it. A thin disc round her waist, `reach` across and
    /// `tuning::disc_thickness` above and below, under her live; it cuts each
    /// body once, and marks it. What the Blade ring and the Blade spin were,
    /// made a consequence of going and getting the shadow rather than an
    /// input of their own.
    ShadowBurst,
    /// Shadow Reaver, **thrown blades**: the Shuriken (one, from her hand or
    /// the shadow's to the crosshair's point), the Tumble's fan (three, turned
    /// down from the crosshair's line) and the Fan's (five, turned level
    /// across it). Which is the move that threw it -- `slot`. Each flies
    /// `reach` at `tuning::thrown_speed` and cuts each body it passes once;
    /// the first blade of a throw to reach a body marks it. See
    /// [`Effect::fan_blade_at`].
    ShadowFan,
    /// Shadow Reaver, the Plunge's landing (2026-10-10). A ring of shadow
    /// running outward from where she landed, out past the blade's own hit,
    /// at `tuning::shadow_ring_speed` to `tuning::shadow_ring_reach`. A small
    /// hit and a shove on each body it passes: the feeling of the blow, not a
    /// second one. The Elementalist's fire ring, made of shadow.
    ShadowRing,
    /// **The Champion's full charges** (exploration 0015, C5). The
    /// **Crescent**: the sword's cut leaving the blade, a wide blade of light
    /// flying out along the crosshair's line, cutting what it passes once.
    Crescent,
    /// The **Shockwave**: the ground broken in a ring round where the hammer
    /// went in, racing out along the floor and throwing up what it passes.
    /// The Meteor's crater is the same ring, wider.
    Shockwave,
    /// **Thousand Cuts**: the cuts he left hanging along the line he ran.
    /// Nothing for a beat; then they land along the whole line, one after
    /// another, and the last throws up whoever is still in it.
    Cuts,
    /// The **Heaven-piercer**: the spear thrown. It flies the crosshair's
    /// line, pierces whoever is on it and pins them, and waits where it
    /// stopped for him to arrive and tear it out.
    Javelin,
    /// Blood mage, **the Bramble** (2026-10-18; the Hemoplague before it): a
    /// field of thorns at the crosshair, `reach` across and
    /// `tuning::plague_height` tall, for `tuning::plague_lasts`. It hurts
    /// everyone inside on its tick -- not a hit: no stun, no shove, so it
    /// holds nobody -- what it spills goes to one stain at its centre, and it
    /// lays her ground across itself. See `state::World::step_the_plague`.
    Plague,
    /// Blood mage, **a Heart** (2026-10-18; the Carpet's slot): a knot of her
    /// blood planted on the floor. `banked` is the blood in it -- blows come
    /// off it, and so does every thrall it sends out -- and it holds her
    /// ground round itself while it stands. See `state::World::step_hearts`.
    Heart,
    /// Blood mage, **a thrall** (2026-10-13): a stain on legs. `banked` is
    /// its essence, exactly a stain's, draining as a stain's would; `home` is
    /// where she sent it. It bites what it reaches, and each bite deals what
    /// it spends and spills that much under its prey. Any one blow kills it,
    /// and it falls back into a stain of what it had, less the blow. See
    /// `state::World::step_thralls`.
    Thrall,
    /// Blood mage, **the Black vines** (2026-10-13): barbed vines erupting
    /// out from where her Hemoplague stood to `reach` over
    /// `tuning::vines_grow`, the blow in `banked` and a bleed on everything
    /// the front passes, then standing for `vines_lasts`, bleeding and
    /// slowing what enters. A finisher. See `state::World::step_the_vines`.
    Vines,
    /// Blood mage, **the Crimson cascade** (2026-10-13): rings of eruptions
    /// going out from `pos`, one every `tuning::cascade_every`, each
    /// `reach` further out; the first ring's blow is `banked` and each after
    /// carries `cascade_decay` of the last. Every stain of hers a ring
    /// crosses is lit. A finisher; also the picture of the Rising reap's
    /// sweep, for its few frames. See `state::World::step_the_cascade`.
    Cascade,
    /// Elementalist. **Fissure's surge** (2026-10-18, from play): the stone
    /// she held churning comes up out of the ground *while it slides*, along
    /// the line the hold bought. `pos` is where it started, `dir` the way it
    /// runs (the floor's slope and all), `reach` how far, `power` the share
    /// of a full hold. Its front ([`Effect::surge_front`]) carries the stone
    /// and everybody standing at it -- her included, so cast at her own feet
    /// it is a ride she can jump off at its speed -- and strikes everybody
    /// else it reaches once, harder and further the longer it was held.
    /// `banked` is the stone it carries, as `aim::Contact::Stone` counts
    /// them, plus one. See `state::World::step_the_surge`.
    Surge,
    /// Shadow Reaver, **the Reaping** (2026-10-19): the picture of a cash-in
    /// at a full tally, and nothing else. It hits nobody, marks nobody and
    /// moves nothing -- the blow that spent the marks already did all of
    /// that. `pos` is the victim's feet when the blow landed, `dir` the flat
    /// line from her to him, and it lives `tuning::reaping_life`. The reward
    /// for executing the whole pattern, made something both players see:
    /// five of her, one a mark -- copies of her shadow body stepping in round
    /// him and all bringing the overhead down at once. See
    /// `docs/design/kits/shadow-reaver.md`.
    Reaping,
    /// Blood mage, **the scythe's head on its chain** (2026-11-04, exploration
    /// 0038): the Cast. `pos` is where it was thrown from and `dir` the line
    /// it flies, at `tuning::cast_speed`, until it **embeds** in the first
    /// thing it meets -- a fighter, a creature, the world. `home` is the head
    /// where it is now, live, and drawn there with its chain back to her
    /// hand. Embedded, `reach` is the leash. Which of its lives it is in, and
    /// for how long, is [`Effect::head_state`]. See `state::World::step_the_head`.
    ScytheHead,
    /// **The Red claw's marks** (2026-11-07): where her charged claw landed,
    /// a picture and nothing else -- the blow was struck by the world the
    /// frame it came out (`state::World::claw_lands`). `dir` is the way the
    /// claw raked, `reach` how wide it was.
    Claw,
    /// The Champion's ability, **the Bear**: a bear of pale light standing
    /// over him that swings one great paw with him. `pos` is his feet as it
    /// was cast, `dir` the flat way he faces and `home` where the paw lands
    /// (`crate::aim::bear_lands`). It is cast as the paw lands, on the frame
    /// his hammer does: the hit is the whole arc the foreleg came down
    /// ([`Effect::bear_arm_at`]), each body once, on its first frame; then it
    /// only fades, held while its owner is in an impact freeze. The descent is
    /// drawn over the end of the wind-up.
    ///
    /// **A new kind goes at the end of this list**: a kind is hashed by its
    /// place in it, so one put in the middle moves other classes' pins.
    Bear,
    /// The Dual mage's ability, **the Twin lance**: one long lance of both
    /// forces, thrust from behind her. `pos` is where it starts and `home`
    /// where it ends, at the first wall (`crate::aim::twin_lance_path`); it
    /// is out to there in `tuning::twin_out` frames and then everything on it
    /// is struck once ([`Effect::twin_lance`]). While its owner is held in an
    /// impact freeze it holds too. After that it only unravels.
    TwinLance,
    /// The Elementalist's ability, **the Vise** (`crate::vise`, where its
    /// whole shape is): a ridge of broken stone from `pos` to `home`, and
    /// stone fingers that rear up there and close. Nothing collides with it
    /// and it is none of her stones.
    Vise,
    /// The Blood mage's ability, **the Thorns** (`crate::thorns`): one wound
    /// on one body, carried with it. Nothing about it reaches anybody else.
    Thorns,
    /// The Reaver's ability, **the Lever**: her crossing by her shadow onto a
    /// body and the blade levered in it. `pos` is her feet where it was cast,
    /// `home` her feet on the body, `dir` from there to where the blade goes
    /// in, and `banked` what she holds on to (`crate::aim::LeverHold`). Once
    /// she leaves, `pos` is where she left from and `home` where she goes.
    /// Where she is in it is a function of `age` ([`Effect::lever_phase`]).
    Lever,
}

/// **The Lever's frames**, each an effect's age: she crosses until
/// [`LeverPhase::arrives`], when the blade goes in; at
/// [`LeverPhase::wrenches`] she heaves it wider; at [`LeverPhase::leaves`]
/// she goes back off the body, `tuning::lever_back` frames of it.
pub struct LeverPhase;

impl LeverPhase {
    pub fn arrives() -> u16 {
        t::lever_go().max(1)
    }

    pub fn wrenches() -> u16 {
        Self::arrives().saturating_add(t::lever_pry().max(1))
    }

    pub fn leaves() -> u16 {
        Self::wrenches().saturating_add(t::lever_hold())
    }

    /// She has stood back off it.
    pub fn over() -> u16 {
        Self::leaves().saturating_add(t::lever_back())
    }
}

/// What the scythe's head is doing (`EffectKind::ScytheHead`), kept in its
/// `banked`: see [`Effect::head_state`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Head {
    /// On its way out along the line.
    Flying,
    /// Bitten into a fighter, who is leashed to her.
    Fighter(usize),
    /// Bitten into the world -- a wall, the floor, a stone, a critter.
    World,
    /// Bitten into a creature (its slot of `World::monsters`).
    Creature(usize),
    /// Torn free, dragging home along the floor.
    Home,
    /// She is being hauled to it.
    Zipping,
}

impl Head {
    const fn code(self) -> i32 {
        match self {
            Head::Flying => 0,
            Head::World => 1,
            Head::Home => 2,
            Head::Zipping => 3,
            Head::Fighter(v) => 8 + v as i32,
            Head::Creature(slot) => 64 + slot as i32,
        }
    }

    const fn of_code(code: i32) -> Head {
        match code {
            1 => Head::World,
            2 => Head::Home,
            3 => Head::Zipping,
            8..=63 => Head::Fighter((code - 8) as usize),
            64.. => Head::Creature((code - 64) as usize),
            _ => Head::Flying,
        }
    }

    /// Is it holding on to something -- the leash, the zip's anchor?
    pub const fn holds(self) -> bool {
        matches!(self, Head::Fighter(_) | Head::World | Head::Creature(_))
    }
}

/// The bit of `Effect::banked` that says wind has caught fire.
const WIND_LIT: i32 = 1 << 30;

/// How many pieces a ring of fire is drawn as.
///
/// Presentation, like [`ROUGH_BEADS`]: the hit test is a distance from the
/// centre, and the renderer draws pieces around it.
pub const RING_PIECES: usize = 12;

/// How many flames a Fire carpet is drawn as.
///
/// Presentation, like [`ROUGH_BEADS`]: the hit test is a capsule along the
/// carpet's line, and the renderer draws a stream of flames carried along it
/// from the near end to the far one -- fire being pushed outward, which is
/// what says why a Thermal off it throws her *along* it as well as up. See
/// [`Effect::carpet_flame`].
pub const CARPET_FLAMES: usize = 10;

/// How many frames one flame takes to be carried the length of a carpet.
/// Presentation, like the count above.
const CARPET_FLOW: u16 = 30;

/// How many pieces a stretch of rough terrain is drawn as.
///
/// Presentation, like [`TETHER_BEADS`]: the hit test is a segment, and the
/// renderer draws pieces that have a place and a size but no direction, so a
/// line on the floor is a row of them.
pub const ROUGH_BEADS: usize = 8;

/// How many arms a Grasp has, and which corner each one leaves by.
///
/// Top left, bottom left, top right, bottom right — the sign pair is
/// `(sideways, vertical)` against the line the ability was aimed along.
pub const GRASP_ARMS: usize = 4;
pub const GRASP_CORNERS: [(i32, i32); GRASP_ARMS] = [(-1, 1), (-1, -1), (1, 1), (1, -1)];

/// How many beads a tether is drawn as.
///
/// It is a **line**, and the renderer draws effects as pieces that have a place
/// and a size but no direction (`game::Piece`), so the line is a row of beads
/// rather than one long cylinder. That is a presentation decision that turned
/// out to be the right read as well: a chain visibly stretches as the two of
/// them part, and visibly is not there any more the frame the leash breaks.
///
/// Nothing in the simulation depends on it -- the hit test is a segment, once,
/// at the catch. See `Effect::tether_bead`.
pub const TETHER_BEADS: usize = 10;

/// How many blades a Guillotine lotus opens with.
///
/// Twelve, and a count rather than a knob for the same reason the Grasp has
/// four arms: it is what the ability *is*. A slider would be a second, worse
/// way of writing the move list.
///
/// It was six, of twice the size and twice the damage each. Six read as beach
/// balls rather than blades -- at a radius wider than a fighter's own, the
/// thing sweeping past was not shaped like anything you could call a blade.
/// Twelve smaller ones at half the damage is the same flower and the same total
/// if you eat all of it, made of pieces that look like what they are.
pub const LOTUS_BLADES: usize = 12;

/// The hit mask has room for every part of every effect against every victim.
///
/// Checked here because the failure is silent and looks like a gameplay bug: a
/// part whose bit falls off the end of the mask is a blade that can cut the
/// same person on every frame of its pass, or -- worse -- one that shares a bit
/// with another blade and goes quiet after that one lands. Going from six
/// blades to twelve is what made this worth stating: at six the mask needed 18
/// bits and a `u32` was fine, at twelve it needs 36 and was not.
///
/// **Sized from what it counts** since four fighters: every part against
/// every fighter and every creature slot, and the two flags the Reaver's
/// thrown shadow keeps at the top ([`crate::state::COMMANDED`],
/// [`crate::state::LEFT_HAND`]). It was a `u128` with an assertion beside
/// it, which held four fighters and two creatures; this holds however many
/// there are, and never less than the 128 bits it was, so a fight of four
/// remembers what it hit bit for bit as it did.
const STRUCK_BITS: usize = {
    let need = LOTUS_BLADES * (MAX_PLAYERS + MAX_MONSTERS) + 2;
    if need > 128 { need } else { 128 }
};

/// An effect's hit mask: see [`Effect::struck`].
pub type Struck = Bits<{ words_for(STRUCK_BITS) }>;

/// The **pool** mask has one bit per effect slot, so a blade can remember
/// which pools it has already drunk from on its way home. It shared the hit
/// mask's word while there were twelve slots, was a `u128` while there were
/// a hundred and twenty-eight, and is now as wide as the pool is.
pub type Drank = Bits<{ words_for(MAX_EFFECTS) }>;

impl EffectKind {
    pub const fn name(self) -> &'static str {
        match self {
            EffectKind::FirePillar => "fire pillar",
            EffectKind::FireTornado => "fire tornado",
            EffectKind::BlackSpike => "black spike",
            EffectKind::Bloodletter => "bloodletter",
            EffectKind::Grasp => "grasp",
            EffectKind::Haemorrhage => "haemorrhage",
            EffectKind::GuillotineLotus => "guillotine lotus",
            EffectKind::LanceBurst => "lance burst",
            EffectKind::Tether => "tether",
            EffectKind::JudgementField => "judgement field",
            EffectKind::Pool => "essence pool",
            EffectKind::Embers => "embers",
            EffectKind::Rough => "rough terrain",
            EffectKind::Updraft => "updraft",
            EffectKind::Downdraft => "downdraft",
            EffectKind::AirRing => "air ring",
            EffectKind::FireRing => "fire ring",
            EffectKind::Quake => "quake",
            EffectKind::AirBall => "air ball",
            EffectKind::FireCarpet => "fire carpet",
            EffectKind::Fountain => "fire fountain",
            EffectKind::Nova => "blood nova",
            EffectKind::Nail => "nail",
            EffectKind::Stars => "twin stars",
            EffectKind::Abyss => "abyss",
            EffectKind::Burst => "burst",
            EffectKind::Sigil => "sigil",
            EffectKind::ShadowWhirl => "shadow whirl",
            EffectKind::ShadowBurst => "shadow burst",
            EffectKind::ShadowFan => "shadow blades",
            EffectKind::ShadowRing => "shadow ring",
            EffectKind::Crescent => "crescent",
            EffectKind::Shockwave => "shockwave",
            EffectKind::Cuts => "thousand cuts",
            EffectKind::Javelin => "javelin",
            EffectKind::Bear => "bear",
            EffectKind::TwinLance => "twin lance",
            EffectKind::Vise => "vise",
            EffectKind::Thorns => "thorns",
            EffectKind::Lever => "lever",
            EffectKind::Plague => "hemoplague",
            EffectKind::Heart => "heart",
            EffectKind::Thrall => "thrall",
            EffectKind::Vines => "black vines",
            EffectKind::Cascade => "crimson cascade",
            EffectKind::Surge => "surge",
            EffectKind::Reaping => "reaping",
            EffectKind::ScytheHead => "scythe's head",
            EffectKind::Claw => "red claw",
        }
    }

    /// Does this come out of the ground?
    ///
    /// A property of the thing rather than of the move that made it: a pillar
    /// of flame comes out of the floor whatever you were doing when you cast
    /// it. It decides where an aimed cast lands -- see `crate::aim::target`.
    ///
    /// A tornado is never itself the answer to that question -- nothing casts
    /// one this way, it only ever comes from a pillar that already stood --
    /// but the match has to say something, so it says what the pillar it came
    /// from would.
    /// **Is it fire?** What lights a floor hazard that ignites -- tar into
    /// burning tar -- and burns away one that burns (web), declared here per
    /// kind the way a move declares its line of effect, rather than named in
    /// the hazard code. Judgement's field is light, not fire.
    pub const fn ignites(self) -> bool {
        matches!(
            self,
            EffectKind::FirePillar
                | EffectKind::FireTornado
                | EffectKind::Embers
                | EffectKind::FireRing
                | EffectKind::FireCarpet
                | EffectKind::Fountain
        )
    }

    pub const fn grounded(self) -> bool {
        match self {
            EffectKind::FirePillar | EffectKind::FireTornado | EffectKind::BlackSpike => true,
            // Both of these are thrown *through* the air along the line the
            // player is looking, so the crosshair means a direction rather than
            // a place on the floor.
            EffectKind::Bloodletter | EffectKind::Grasp | EffectKind::Haemorrhage => false,
            // Neither. It erupts at the shadow, wherever the shadow happens to
            // be standing -- which is the fourth line of effect, and the only
            // move in the game that uses it. See `aim::mechanic_path`.
            EffectKind::GuillotineLotus => false,
            // The burst goes off where the line stopped, which is a point in
            // the air rather than a patch of floor, and the tether is a line
            // through the air by construction. Judgement's field is the ground
            // the strike left, so it is the one of the three that is.
            EffectKind::LanceBurst | EffectKind::Tether => false,
            EffectKind::JudgementField => true,
            EffectKind::Pool => true,
            // Wherever it burst. Nothing casts one at a place: it is left by
            // a shot, and the shot decided where.
            EffectKind::Embers => false,
            EffectKind::Rough => true,
            // On her, not at a place: nothing aims these.
            EffectKind::Updraft
            | EffectKind::Downdraft
            | EffectKind::AirRing
            | EffectKind::FireRing => true,
            EffectKind::Quake => true,
            // A ball rolls on the floor and the wash stands on it; the carpet
            // hangs in the air where she laid it.
            EffectKind::AirBall | EffectKind::Fountain => true,
            EffectKind::FireCarpet => false,
            EffectKind::Surge => true,
            // Round her, wherever she stood; thrown along her aim.
            EffectKind::Nova => true,
            EffectKind::Nail => false,
            // Her bolts, the burst and the ray are in the air where they were
            // thrown; the well is on the floor.
            EffectKind::Stars | EffectKind::Burst => false,
            EffectKind::Abyss | EffectKind::Sigil => true,
            // On the shadow, wherever it is; thrown along her aim; and a ring
            // on the floor where she landed.
            EffectKind::ShadowWhirl | EffectKind::ShadowFan => false,
            EffectKind::ShadowBurst | EffectKind::ShadowRing => true,
            // Thrown along the crosshair's line, and hanging on the line he
            // ran; the ring is the floor breaking.
            EffectKind::Crescent
            | EffectKind::Cuts
            | EffectKind::Javelin
            | EffectKind::Bear
            | EffectKind::TwinLance
            | EffectKind::Lever => false,
            EffectKind::Shockwave => true,
            // A cloud standing on the floor where she aimed it, and the rest
            // of hers on the floor too -- the cone is drawn from her feet.
            EffectKind::Plague
            | EffectKind::Heart
            | EffectKind::Thrall
            | EffectKind::Vines
            | EffectKind::Cascade => true,
            // Stood up on the floor behind whoever took the cut.
            EffectKind::Reaping => true,
            // Thrown along the crosshair's line.
            EffectKind::ScytheHead => false,
            // Raked where the hold put it.
            EffectKind::Claw => true,
            // Torn out of the floor, to a place on it.
            EffectKind::Vise => true,
            // In a body, not on the floor.
            EffectKind::Thorns => false,
        }
    }

    /// Does it stay where it was put?
    ///
    /// The two that do are places on the map and are drawn and tested where
    /// they were cast. The ones that do not work out where they are from their
    /// age -- see the module header.
    ///
    /// **The tornado is not one of these**, even though it moves: this
    /// question is about a one-shot pass that gets marked struck once landed
    /// (see `state::World::gore_the_creature`), and a tornado hits over and
    /// over on a tick the way the pillar it came from did, not once like a
    /// thrown blade.
    pub const fn travels(self) -> bool {
        matches!(
            self,
            EffectKind::Bloodletter
                | EffectKind::Grasp
                | EffectKind::Tether
                | EffectKind::Haemorrhage
                | EffectKind::Nail
                | EffectKind::ShadowFan
                | EffectKind::Crescent
                | EffectKind::Javelin
                | EffectKind::ScytheHead
        )
    }

    /// Does it cut the creature once a pass, rather than on a tick?
    ///
    /// Everything that [`travels`](Self::travels), and the Guillotine lotus,
    /// which does not travel -- it sits on the shadow -- but is twelve blades
    /// each with a way out and a way home, exactly like a thrown one. It was
    /// left out when this was the `travels` question, so its blades never
    /// marked the creature struck and every one of them touching it cut it
    /// again on every frame: well over a thousand health for one Guillotine.
    pub const fn once_a_pass(self) -> bool {
        self.travels()
            || matches!(
                self,
                EffectKind::GuillotineLotus
                    | EffectKind::ShadowBurst
                    | EffectKind::ShadowRing
                    | EffectKind::Shockwave
                    | EffectKind::Cuts
                    | EffectKind::Surge
                    | EffectKind::Bear
                    | EffectKind::TwinLance
                    | EffectKind::Vise
                    | EffectKind::Thorns
            )
    }

    /// Does a grab in the move table mean anything for this effect?
    ///
    /// Only the Grasp, and only as the payoff for catching somebody with every
    /// one of its arms -- see the Grasp branch of `state::World::apply_effect`
    /// for why it cannot be per-arm. Everything else delivered by an effect
    /// carries damage, stun, blockstun, knockback and launch, and would drop a
    /// grab on the floor; the frame table says so rather than showing a knob
    /// nothing reads.
    pub const fn seizes(self) -> bool {
        matches!(self, EffectKind::Grasp)
    }

    /// Does its centre move after it is cast?
    ///
    /// One does. The lotus is anchored to the Reaver's shadow rather than to a
    /// patch of ground, so recalling the shadow takes the blades with it. Kept
    /// apart from [`travels`](Self::travels), which is about how the *cast* was
    /// aimed: what a lotus is thrown at is not a direction, and what it does
    /// after is not standing still.
    pub const fn follows_the_mechanic(self) -> bool {
        matches!(self, EffectKind::GuillotineLotus | EffectKind::ShadowWhirl)
    }

    /// Does its centre stay under its **caster's feet**?
    ///
    /// One does. The Downdraft is a column she carries down with her: it is
    /// under her while she falls, and where she lands is where it bursts.
    pub const fn follows_the_caster(self) -> bool {
        matches!(self, EffectKind::Downdraft | EffectKind::ShadowBurst)
    }

    /// Does it come back to whoever threw it, rather than to where it was
    /// thrown from?
    ///
    /// One does. The Blood mage's blade is caught, and a catch is a thing that
    /// happens between two objects: a blade returning to a patch of air the
    /// caster has since walked out of has not been caught by anybody. Its
    /// `home` is refreshed from the owner every frame -- see
    /// `state::World::step_effects` -- and the return leg is drawn to it.
    pub const fn comes_home(self) -> bool {
        matches!(self, EffectKind::Bloodletter)
    }

    /// Which move index spawns this, for the move tables.
    pub const fn from_code(code: u8) -> Option<EffectKind> {
        match code {
            1 => Some(EffectKind::FirePillar),
            2 => Some(EffectKind::BlackSpike),
            3 => Some(EffectKind::Bloodletter),
            4 => Some(EffectKind::Grasp),
            5 => Some(EffectKind::GuillotineLotus),
            6 => Some(EffectKind::LanceBurst),
            7 => Some(EffectKind::Tether),
            8 => Some(EffectKind::JudgementField),
            // Listed so the numbering is complete; no move's row says it. A
            // pool is what a hit leaves, not what a cast places.
            9 => Some(EffectKind::Pool),
            10 => Some(EffectKind::Haemorrhage),
            // Listed so the numbering is complete; no move's row says it. A
            // cloud is what a burst leaves, not what a cast places.
            11 => Some(EffectKind::Embers),
            12 => Some(EffectKind::Rough),
            13 => Some(EffectKind::Updraft),
            14 => Some(EffectKind::Downdraft),
            15 => Some(EffectKind::AirRing),
            16 => Some(EffectKind::FireRing),
            17 => Some(EffectKind::Quake),
            // Listed so the numbering is complete; no move's row says them.
            // Each is placed by the world from the move that makes it -- the
            // ball at the press, the carpet along the look, the wash under
            // her feet -- rather than at an aimed point.
            18 => Some(EffectKind::AirBall),
            19 => Some(EffectKind::FireCarpet),
            20 => Some(EffectKind::Fountain),
            // The Dual mage's, 2026-10-09: the bolts fly from her hand along
            // the aim, and the well lands where the crosshair met the floor.
            // 21 was the Shade bolt, retired 2026-10-12. The stars are
            // placed on her by the world when Binary is thrown, not by a row.
            22 => Some(EffectKind::Stars),
            23 => Some(EffectKind::Abyss),
            // The Reaver's, 2026-10-10: listed so the numbering is complete;
            // each is put in the world by the move that makes it, at the
            // shadow, her hand or her feet. See `state::World::advance`.
            24 => Some(EffectKind::ShadowWhirl),
            25 => Some(EffectKind::ShadowBurst),
            26 => Some(EffectKind::ShadowFan),
            27 => Some(EffectKind::ShadowRing),
            // The Champion's, 2026-10-12: listed so the numbering is
            // complete; each is put in the world by the full charge that
            // makes it. See `state::World::champion_comes_out`.
            28 => Some(EffectKind::Crescent),
            29 => Some(EffectKind::Shockwave),
            30 => Some(EffectKind::Cuts),
            31 => Some(EffectKind::Javelin),
            // The Blood mage's cloud, 2026-10-12: cast at the crosshair's
            // spot on the floor like any grounded thing.
            32 => Some(EffectKind::Plague),
            // The rest of hers are put in the world by the move that makes
            // them; listed so the numbering is complete.
            33 => Some(EffectKind::Heart),
            34 => Some(EffectKind::Thrall),
            35 => Some(EffectKind::Vines),
            // 36 was the Blood golem, retired 2026-10-18.
            37 => Some(EffectKind::Cascade),
            // The Cast's head, 2026-11-04: thrown from her hand along the aim.
            38 => Some(EffectKind::ScytheHead),
            // The Red claw's marks, 2026-11-07: raked where her hold put it.
            39 => Some(EffectKind::Claw),
            // The Champion's Bear, put in the world by his ability's swing.
            40 => Some(EffectKind::Bear),
            // The Dual mage's Twin lance, put in the world by her ability.
            41 => Some(EffectKind::TwinLance),
            // The Elementalist's Vise, torn up by her ability.
            42 => Some(EffectKind::Vise),
            // 43 is kept, unused.
            // The Reaver's Lever, put in the world by her ability.
            44 => Some(EffectKind::Lever),
            // The Blood mage's Thorns, her ability.
            45 => Some(EffectKind::Thorns),
            _ => None,
        }
    }

    /// How long one of these lives, in frames.
    ///
    /// **A tornado never actually asks this.** It is never cast fresh through
    /// [`Effect::cast`] -- it only ever comes from mutating a standing
    /// `FirePillar` in place, `age` and `life` both left exactly as they
    /// were, so what is left of the pillar's own life is what it gets to
    /// travel on. The arm exists because the match still has to answer for
    /// every kind; it gives the pillar's own number, since that is the
    /// closest thing to a true answer.
    pub fn life(self) -> u16 {
        match self {
            EffectKind::FirePillar | EffectKind::FireTornado => t::pillar_life(),
            EffectKind::BlackSpike => t::spike_erupt(),
            EffectKind::Bloodletter => t::bloodletter_flight(),
            EffectKind::Grasp => t::grasp_flight(),
            EffectKind::Haemorrhage => t::haemorrhage_flight(),
            // Out, held open, and home again. Three knobs rather than one
            // because they are three different decisions: how fast it opens is
            // spectacle, how long it hangs is how much time the victim has to
            // leave, and how long it takes to come back is how far the blades
            // can drag a recalled shadow.
            EffectKind::GuillotineLotus => t::lotus_erupt()
                .saturating_add(t::lotus_hold())
                .saturating_add(t::lotus_return()),
            EffectKind::LanceBurst => t::lance_burst_life(),
            EffectKind::Tether => t::tether_life(),
            EffectKind::JudgementField => t::judgement_field_life(),
            // A pool has no clock. It is gone when it has drained, which is
            // volume, not frames -- see `state::World::step_effects`.
            EffectKind::Pool => u16::MAX,
            EffectKind::Embers => t::embers_life(),
            EffectKind::Rough => t::rough_life(),
            EffectKind::Updraft | EffectKind::Downdraft => t::draft_life(),
            EffectKind::AirRing => t::air_ring_life(),
            EffectKind::Quake => t::quake_shake(),
            // Out to its reach at its speed, and gone: a ring that stood
            // still at full size would be a second pillar.
            EffectKind::FireRing => {
                let speed = t::fire_ring_speed().max(Fx::ONE);
                t::fire_ring_reach()
                    .div(speed)
                    .div(crate::DT)
                    .to_int()
                    .max(1) as u16
            }
            // A ball has no clock: it is gone when it has shrunk away, which
            // is a size rather than a count -- see `state::World::roll_the_balls`.
            EffectKind::AirBall => u16::MAX,
            EffectKind::FireCarpet => t::carpet_life(),
            EffectKind::Fountain => t::fountain_life(),
            // The burst is its first frame; the rest is the picture of it.
            EffectKind::Nova => t::air_ring_life(),
            EffectKind::Nail => t::nail_flight(),
            EffectKind::Stars => t::binary_orbits(),
            EffectKind::Abyss => t::abyss_life(),
            EffectKind::Burst => t::spell_flash(),
            EffectKind::Sigil => t::sigil_lasts(),
            // The flight out and the spin, which is when the shadow comes home.
            EffectKind::ShadowWhirl => t::shadow_send_frames().saturating_add(t::whirl_lasts()),
            EffectKind::ShadowBurst => t::burst_life(),
            // A throw's flight is set by how far it goes, at the throw: see
            // `state::World::throw_blades`. This is only the default.
            EffectKind::ShadowFan => 1,
            EffectKind::ShadowRing => {
                let speed = t::shadow_ring_speed().max(Fx::ONE);
                t::shadow_ring_reach()
                    .div(speed)
                    .div(crate::DT)
                    .to_int()
                    .max(1) as u16
            }
            // Out its length at its speed. A javelin waits after for him.
            EffectKind::Crescent => frames_to(t::crescent_reach(), t::crescent_speed()),
            EffectKind::Javelin => {
                frames_to(t::crescent_reach(), t::javelin_speed()).saturating_add(t::javelin_rest())
            }
            // A ring's flight is its reach, which is the move's: set at the
            // cast. This is only the default.
            EffectKind::Shockwave => frames_to(t::shockwave_reach(), t::shockwave_speed()),
            // The blow on its first frame, then the fade.
            EffectKind::Bear => t::bear_linger().max(1),
            EffectKind::TwinLance => t::twin_out().saturating_add(t::twin_linger()),
            EffectKind::Lever => (LeverPhase::leaves())
                .saturating_add(t::lever_back())
                .saturating_add(t::lever_linger()),
            // The beat, then every cut.
            EffectKind::Cuts => t::cuts_delay()
                .saturating_add(t::cuts_every().saturating_mul(t::cuts_count().max(1) as u16))
                .saturating_add(1),
            EffectKind::Plague => t::plague_lasts(),
            // The carpet, a thrall and the golem have no clock: the carpet
            // breaks when she lets go, the other two are gone when they run
            // dry -- see `state::World::step_carpets` and `step_thralls`.
            EffectKind::Heart | EffectKind::Thrall => u16::MAX,
            EffectKind::Vines => t::vines_lasts(),
            EffectKind::Cascade => t::spell_flash().saturating_mul(2),
            // Set where it is made: as long as its run takes
            // (`Effect::surge`).
            EffectKind::Surge => 1,
            EffectKind::Reaping => t::reaping_life(),
            // No clock: it is gone when it is home, or when she arrives at
            // it -- see `state::World::step_the_head`.
            EffectKind::ScytheHead => u16::MAX,
            EffectKind::Claw => t::reaping_life(),
            // Set where it is made, by how far it runs.
            EffectKind::Vise => t::vise_run()
                .saturating_add(t::vise_close())
                .saturating_add(t::vise_stand())
                .saturating_add(t::vise_crumble()),
            EffectKind::Thorns => crate::thorns::life(),
        }
    }

    /// What it deals each time it connects.
    ///
    /// The two that stay put have a number of their own, because the move that
    /// placed them **also** hit on its own at the moment of casting and the two
    /// are not the same event: a fire pillar's eruption is not its burn. The
    /// two that travel take the move's, because for those the effect *is* the
    /// hit — the caster's body never touches anybody.
    ///
    /// The tornado takes the pillar's own number rather than a number of its
    /// own -- it is the same fire, still burning on the same tick, now also
    /// dragging you toward it. What is new about it is the pull, not the burn.
    pub fn damage(self, m: &Move) -> i32 {
        match self {
            EffectKind::FirePillar | EffectKind::FireTornado => t::pillar_damage(),
            EffectKind::BlackSpike => m.damage,
            EffectKind::Bloodletter
            | EffectKind::Grasp
            | EffectKind::GuillotineLotus
            | EffectKind::Haemorrhage => m.damage,
            // All three of the Dual mage's carry a number of their own, for the
            // same reason a pillar does: the move that threw them hit on its
            // own and the two are not the same event. The light Lance's line is
            // a poke and its burst is the ability; Judgement's strike is the
            // damage and its field is the ground it left; and the dark Lance
            // has no strike at all, so the drain is all there is.
            EffectKind::LanceBurst => t::lance_burst_damage(),
            EffectKind::Tether => t::tether_drain(),
            EffectKind::JudgementField => t::judgement_field_damage(),
            EffectKind::Pool => 0,
            // A number of its own, for the pillar's reason: the burst that
            // left it hit on its own, and the burn is a different event.
            EffectKind::Embers => t::embers_damage(),
            // Slows, and nothing else. Broken ground is a place you would
            // rather not be standing, not a place that hurts.
            EffectKind::Rough => 0,
            // Air moves things and hurts nobody.
            EffectKind::Updraft | EffectKind::Downdraft | EffectKind::AirRing => 0,
            EffectKind::FireRing => t::fire_ring_damage(),
            // The eruption's number; the shake itself only staggers.
            EffectKind::Quake => t::quake_damage(),
            // Air moves things and hurts nobody.
            EffectKind::AirBall => 0,
            // A number of its own, for the pillar's reason.
            EffectKind::FireCarpet => t::carpet_damage(),
            // The wash's tick. The burst it opens with is the move's number,
            // and is a different event -- the pillar's reason.
            EffectKind::Fountain => t::fountain_damage(),
            // Both are the move's own hit: nothing else hits when they are
            // thrown. The nova's is scaled by the hold where it bursts.
            EffectKind::Nova | EffectKind::Nail => m.damage,
            // A star's strike and a sigil's burn are numbers of their own, for
            // the pillar's reason; the black sun's tick and a burst are the
            // move's own.
            EffectKind::Stars => t::binary_damage(),
            EffectKind::Sigil => t::sigil_burn(),
            EffectKind::Abyss | EffectKind::Burst => m.damage,
            // The move's own cut, each time it lands; the ring's is its own,
            // because the blow it follows already hit.
            EffectKind::ShadowWhirl | EffectKind::ShadowFan => m.damage,
            // Not a move's: it is what collecting the shadow does.
            EffectKind::ShadowBurst => t::burst_damage(),
            EffectKind::ShadowRing => t::shadow_ring_damage(),
            // A number of its own each, for the pillar's reason: the swing
            // that threw it hit on its own, and the two are not one event.
            EffectKind::Crescent => t::crescent_damage(),
            // The Meteor's crater is the same ring and deals its own: see
            // `Effect::damage`, which knows which move left it.
            EffectKind::Shockwave => t::shockwave_damage(),
            // Per cut; the last is its own (`Effect::cut_damage`).
            EffectKind::Cuts => t::cuts_damage(),
            // The spear is the hit: the move's own number.
            EffectKind::Javelin => m.damage,
            // A number of its own: his hammer hit on its own, and the paw is
            // the great one.
            EffectKind::Bear => t::bear_damage(),
            EffectKind::TwinLance => m.damage,
            EffectKind::Vise | EffectKind::Thorns => m.damage,
            // The blade going in; the wrench is [`Effect::damage`]'s.
            EffectKind::Lever => m.damage,
            // The move's own number, on every tick.
            EffectKind::Plague => m.damage,
            // The move's own number: the thorns' tick, the cone's blow, the
            // surge's strike at a tap. A thrall's bite is what it spends, not
            // a number of its own, and a heart hits nobody.
            EffectKind::Vines | EffectKind::Cascade | EffectKind::Surge => m.damage,
            // The Reaping is a picture: the blow that cashed did the damage.
            EffectKind::Thrall | EffectKind::Heart | EffectKind::Reaping => 0,
            // The bite is the move's own number.
            EffectKind::ScytheHead => m.damage,
            // The claw's row: what `World::claw_lands` cuts a creature or a
            // critter for, through this effect, the frame it lands. Its marks
            // are a picture after that and strike nothing.
            EffectKind::Claw => m.damage,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Effect {
    pub kind: EffectKind,
    /// Who made it. An effect never hurts its owner.
    pub owner: u8,
    /// Which move made it.
    ///
    /// Kept rather than copying out the half-dozen numbers an effect needs,
    /// because a detached hit wants everything an attached one has: how far it
    /// goes, what it deals, how long it stuns, whether guard stops it. One
    /// lookup answers all of that from the same table the move itself reads, so
    /// there is no second copy of an ability's numbers to disagree with the
    /// first.
    pub class: Class,
    pub slot: u8,
    /// Where it was cast. For the two that stay put this is where they are; for
    /// the two that travel it is where they left from and where they come back
    /// to.
    pub pos: V3,
    /// The line it was thrown along, as a unit vector. Zero for the two that do
    /// not go anywhere.
    pub dir: V3,
    /// Frames since it appeared. Growth is a function of this, so it is a pure
    /// function of the snapshot and rollback reproduces it exactly.
    pub age: u16,
    pub life: u16,
    /// Who has already been hit, and by which part.
    ///
    /// One bit per (part, victim). A blade has two parts — the pass out and the
    /// pass back — and clears the mask between them, so it can catch the same
    /// person twice. A Grasp has four, one per arm, and never clears: an arm
    /// hits you once, and how many *different* arms have is exactly the
    /// question the root is asking. A lotus has twelve, and clears at the turn
    /// the way the blade does.
    ///
    /// A `u128`, and the lotus is what costs it: twelve parts against five
    /// victims is sixty bits. It was a `u32` at six blades, which fitted
    /// exactly and would have silently truncated at twelve, and a `u64` until
    /// there were four fighters -- see the assertion beside
    /// [`LOTUS_BLADES`], which is there so the next count change fails to
    /// compile rather than failing to cut.
    pub struck: Struck,
    /// Which pools this has drunk from: one bit per effect slot
    /// ([`Effect::drank_from`]). Cleared with the hits.
    pub drank: Drank,
    /// How far this one travels, which is normally the move's own `reach`.
    ///
    /// On the row for every effect rather than read back off the move, because
    /// a channelled move does not have one answer: the Grasp's arms converge
    /// wherever the caster wound the aim marker to, and the marker is gone by
    /// the time the arms exist. See `state::step_channel`.
    pub reach: Fx,
    /// Where a returning effect is heading, live.
    ///
    /// The caster's ability origin for anything that [`comes_home`], refreshed
    /// every frame, and the cast position for everything else -- so an effect
    /// nobody updates flies exactly the arc it always did.
    ///
    /// Separate from `pos`, which for the blade stays the point it was thrown
    /// from: the *outward* leg is the line the crosshair picked and moving it
    /// after the throw would be aiming an ability that is already out. Only the
    /// way home follows anybody.
    ///
    /// [`comes_home`]: EffectKind::comes_home
    pub home: V3,
    /// Damage this has dealt and not yet paid back.
    ///
    /// Only the blade uses it. The archive is specific that the health arrives
    /// **when it returns**, which is the whole risk of the ability: the cut
    /// lands immediately and the payment has to survive the flight home.
    ///
    /// A fire tornado banks something else in the same field: `age` the
    /// instant it was cut loose, so [`tornado_pos`](Self::tornado_pos) can
    /// measure its flight from that moment on rather than from when the
    /// pillar it came from was first planted. See `state::World::fire_the_cataclysm`.
    pub banked: i32,
    /// What the caster's bar was worth when this was thrown, as a multiplier.
    ///
    /// [`Fx::ONE`] for five of the six classes, and the Dual mage's depth curve
    /// for the sixth -- see `state::depth`. It scales what this deals and how
    /// big it is, so a Judgement thrown from the centre leaves a puddle and one
    /// thrown from the edge leaves the biggest thing in the game.
    ///
    /// **Fixed at the cast, not read live**, and that is the overlay's rule
    /// rather than a design preference: `field_radius` is what the hit test
    /// uses *and* what the renderer draws, so it has to be a number the
    /// renderer can get at without knowing where the caster is standing this
    /// frame. A size that changed under a thing already in the world would also
    /// be a hazard that moved after you decided to walk round it.
    pub power: Fx,
}

impl Effect {
    /// Put one into the world.
    pub fn cast(
        kind: EffectKind,
        owner: u8,
        class: Class,
        slot: u8,
        pos: V3,
        dir: V3,
        reach: Fx,
    ) -> Effect {
        Effect {
            kind,
            owner,
            class,
            slot,
            pos,
            dir,
            age: 0,
            life: kind.life().max(1),
            struck: Struck::EMPTY,
            drank: Drank::EMPTY,
            reach,
            home: pos,
            banked: 0,
            power: Fx::ONE,
        }
    }

    /// What water does to this one (`crate::water`, "a shot through
    /// water"). **Every kind is named**: a new one does not compile until it
    /// says.
    pub fn water(&self) -> crate::water::Soak {
        use crate::water::Soak;
        match self.kind {
            // Thrown, or delivered along a line.
            EffectKind::Bloodletter
            | EffectKind::Grasp
            | EffectKind::Haemorrhage
            | EffectKind::Nail
            | EffectKind::GuillotineLotus
            | EffectKind::LanceBurst
            | EffectKind::Tether
            | EffectKind::ShadowWhirl
            | EffectKind::ShadowFan
            | EffectKind::Crescent
            | EffectKind::Javelin
            | EffectKind::ScytheHead => Soak::Shot,
            // Fire.
            EffectKind::FirePillar
            | EffectKind::FireTornado
            | EffectKind::Embers
            | EffectKind::FireRing
            | EffectKind::FireCarpet
            | EffectKind::Fountain => Soak::Fire,
            // Judgement's columns and the storm's bolts come down from above;
            // the other bursts go off round her.
            EffectKind::Burst => {
                if matches!(self.class, Class::DualMage)
                    && matches!(
                        self.slot,
                        crate::moves::dual::JUDGEMENT | crate::moves::dual::STORM
                    )
                {
                    Soak::Strike
                } else {
                    Soak::No
                }
            }
            // Places on the floor, what rises out of it, blows in hand,
            // air, and things that walk.
            EffectKind::BlackSpike
            | EffectKind::JudgementField
            | EffectKind::Pool
            | EffectKind::Rough
            | EffectKind::Updraft
            | EffectKind::Downdraft
            | EffectKind::AirRing
            | EffectKind::Quake
            | EffectKind::AirBall
            | EffectKind::Nova
            | EffectKind::Stars
            | EffectKind::Abyss
            | EffectKind::Sigil
            | EffectKind::ShadowBurst
            | EffectKind::ShadowRing
            | EffectKind::Shockwave
            | EffectKind::Cuts
            | EffectKind::Plague
            | EffectKind::Heart
            | EffectKind::Thrall
            | EffectKind::Vines
            | EffectKind::Cascade
            | EffectKind::Surge
            | EffectKind::Reaping
            | EffectKind::Claw
            | EffectKind::Bear
            // Water shortens it as it is aimed (`aim::soaked`).
            | EffectKind::TwinLance
            | EffectKind::Vise
            | EffectKind::Thorns
            // A blade, not a force that water takes the edge off.
            | EffectKind::Lever => Soak::No,
        }
    }

    /// The move that made this.
    pub fn source(&self) -> Move {
        crate::moves::get(self.class, self.slot)
    }

    /// What this effect does to whatever it touches, over and above damage.
    ///
    /// One place rather than three, because the creature is offered the same
    /// control a fighter gets and the two should never be able to disagree
    /// about what a Black spike does. The fighter path still applies its own
    /// separately: a fighter takes the whole of it and a monster does not --
    /// see `monster::Monster::take_control`.
    pub fn control(&self) -> crate::monster::Control {
        use crate::monster::Control;
        use crate::tuning as t;
        match self.kind {
            EffectKind::BlackSpike => Control::slowing(t::slow_frames(), t::spike_slow()),
            EffectKind::GuillotineLotus => Control::slowing(t::slow_frames(), t::lotus_slow()),
            EffectKind::Grasp => Control::grabbing(self.source().grabs),
            // Her cloud and her vines slow what is in them.
            EffectKind::Plague => {
                Control::slowing(t::plague_tick().saturating_add(10), t::plague_slow())
            }
            EffectKind::Vines => {
                Control::slowing(t::vines_tick().saturating_add(10), t::plague_slow())
            }
            // Only the closing roots; the ridge under it is a blow.
            EffectKind::Vise if self.age >= self.vise_slam() => Control::grabbing(t::vise_pin()),
            _ => Control::default(),
        }
    }

    /// What it deals each time it connects, at the power it was thrown with.
    pub fn damage(&self) -> i32 {
        let raw = if self.kind == EffectKind::Shockwave
            && self.class == Class::Champion
            && self.slot == crate::moves::champion::METEOR
        {
            t::meteor_ring_damage()
        } else if self.kind == EffectKind::Lever && self.age >= LeverPhase::wrenches() {
            t::lever_wrench_damage()
        } else {
            self.kind.damage(&self.source())
        };
        Fx::from_int(raw).mul(self.power).to_int()
    }

    /// Percent of what it deals that goes back to the caster.
    pub fn leech(&self) -> u8 {
        self.source().leech
    }

    /// Health owed for `dealt` damage.
    pub fn leeched(&self, dealt: i32) -> i32 {
        if self.finishes() {
            return dealt.max(0) * crate::tuning::finisher_repays() / 100;
        }
        self.source().leeched(dealt)
    }

    /// Is this one of the Blood mage's finishers in the world -- the Black
    /// vines, the golem, or the Crimson cascade's eruptions -- whose blows
    /// pay back the grey the finisher burned (`Player::owed`)?
    pub const fn finishes(&self) -> bool {
        matches!(self.class, Class::BloodMage)
            && (matches!(self.kind, EffectKind::Vines)
                || (matches!(self.kind, EffectKind::BlackSpike)
                    && self.banked >= crate::state::SPIKE_SCALED
                    && self.banked < crate::state::SPIKE_ECHO))
    }

    /// How far through its life, as a fraction.
    ///
    /// Fixed point, so growth curves are deterministic. Saturates at one rather
    /// than running past, since an effect is removed the frame it expires.
    pub fn progress(&self) -> Fx {
        if self.life == 0 {
            return Fx::ONE;
        }
        let p = Fx::from_int(self.age as i32).div(Fx::from_int(self.life as i32));
        if p.raw() > Fx::ONE.raw() { Fx::ONE } else { p }
    }

    /// The two volumes a fire pillar occupies: a wide base and a taller, only
    /// slightly wider column above it.
    ///
    /// Two rather than one because they are different threats. The base is what
    /// catches someone walking into it; the column is what stops them jumping
    /// over. A single growing cylinder would make those one decision, and the
    /// pillar would be either useless against a jump or unavoidable on the
    /// ground.
    ///
    /// **A tornado grows on the same curve its pillar was already growing
    /// on**, against `age` left exactly as it was the instant Cataclysm cut
    /// it loose -- see `state::World::fire_the_cataclysm`, which never
    /// resets it. It is not a new thing that starts moving already finished:
    /// one caught early keeps erupting into itself while it travels, the
    /// same growth a planted pillar would have shown standing still, and one
    /// caught late is already as grown as it was ever going to get and stays
    /// that way. How long it then gets to keep existing is a different
    /// question, asked apart from this one -- see `tuning::tornado_travel_life`.
    pub fn pillar_volumes(&self) -> (Pillar, Pillar) {
        let grown = self.progress();
        let base = Pillar {
            radius: lerp(
                t::pillar_base_radius_start(),
                t::pillar_base_radius(),
                grown,
            ),
            bottom: Fx::ZERO,
            top: t::pillar_base_height(),
        };
        // The column takes the top four fifths, and widens far less than the
        // base does -- it grows *up* rather than *out*.
        let column = Pillar {
            radius: lerp(t::pillar_radius_start(), t::pillar_column_radius(), grown),
            bottom: t::pillar_base_height(),
            top: lerp(t::pillar_height_start(), t::pillar_height(), grown),
        };
        (base, column)
    }

    /// Where a tornado's centre is this frame.
    ///
    /// A pure function of `age`, not a velocity: `pos` is where the pillar it
    /// was cut loose from stood -- which does not move, so it is equally
    /// where the tornado started -- `dir` is the line Cataclysm was aimed
    /// along, and how far past `pos` it has arrived is *however many frames
    /// have passed since it was cut loose* of `tornado_speed`. That is `age`
    /// minus `banked`, not `age` alone: `age` keeps counting from when the
    /// pillar was first planted, because [`pillar_volumes`](Self::pillar_volumes)
    /// needs the growth to be continuous across the moment it starts moving,
    /// but the flight cannot be measured against the same clock a stationary
    /// pillar was already running -- `state::World::fire_the_cataclysm` banks
    /// the age it had at that exact moment, and this subtracts it back off. A
    /// rollback re-simulating the middle of its flight computes the same
    /// point every time it asks, rather than integrating toward it one frame
    /// at a time and landing somewhere near. Meaningless -- and never called
    /// -- on anything but a [`EffectKind::FireTornado`].
    /// The ball of sparks an ember cloud occupies, as the slab the pillar
    /// test already understands: `reach` is its radius, and it reaches that
    /// far above and below its centre.
    ///
    /// **Not a sphere**, deliberately: a cylinder is what `aim::first_along`
    /// traces and what `Pillar::contains` tests, and a cloud that was a
    /// sphere to the shot and a cylinder to the body would light a Gale that
    /// then flew past somebody standing in exactly the same fire. One shape,
    /// both questions.
    pub fn ember_volume(&self) -> Pillar {
        Pillar {
            radius: self.reach,
            bottom: Fx::ZERO.sub(self.reach),
            top: self.reach,
        }
    }

    pub fn tornado_pos(&self) -> V3 {
        let flying = self.age.saturating_sub(self.banked as u16);
        let travelled = t::tornado_speed().mul(Fx::from_int(flying as i32)).mul(DT);
        self.pos.add(self.dir.scale(travelled))
    }

    /// The volume a black spike occupies: a disc of ground with a spike
    /// standing in the middle of it.
    ///
    /// A slab rather than a flat circle, so that **a drain field can be jumped
    /// over**. It used to be tested on flat distance alone, which made it the
    /// one hazard in the game with infinite height -- you could be draining
    /// three metres above it at the top of a jump. Height decides a pillar and
    /// it decides this, for the same reason: what you can see is a thing of a
    /// certain size, and the hit test should agree with your eyes.
    pub fn spike_volume(&self) -> Pillar {
        // An eruption spreads out from its middle over `erupt_spread` frames
        // (2026-10-19): what it reaches, and the stains it sets off, grow
        // with it.
        let radius = if self.spreads() {
            let spread = t::erupt_spread().max(1) as i32;
            let grown = Fx::ratio((self.age as i32).clamp(1, spread), spread);
            self.reach.mul(grown)
        } else {
            self.reach
        };
        Pillar {
            // The disc it came out of: the move's own radius on bare floor,
            // the eruption's when it came up out of a pool. See
            // `state::World::advance`.
            radius,
            bottom: Fx::ZERO,
            top: if self.erupted() {
                t::erupt_height()
            } else {
                t::spike_height()
            },
        }
    }

    /// Did this spike come up out of a pool, at the pool's size? A bare-floor
    /// spike did its hitting through the move's own disc and is only a thing
    /// to look at; an erupted one delivers the hit itself, once.
    pub const fn erupted(&self) -> bool {
        matches!(self.kind, EffectKind::BlackSpike) && self.banked > 0
    }

    /// Radius of a field effect. Drain fields do not grow; they are a place.
    pub fn field_radius(&self) -> Fx {
        // **The majors grow along a steeper curve** (2026-10-12): the black
        // sun and Judgement's great sigil are read off `dual::major_size`
        // rather than the depth curve, so from an empty bar they are modest
        // and from a full one the biggest thing on the screen.
        let size = match self.kind {
            EffectKind::Abyss | EffectKind::JudgementField => crate::dual::major_size(self.power),
            // A burst is made the size it is: its `power` is what it deals.
            EffectKind::Burst => Fx::ONE,
            // The Blood mage's strong version hits harder, never wider: her
            // `power` is what her ground was worth when she cast it.
            _ if matches!(self.class, crate::class::Class::BloodMage) => Fx::ONE,
            _ => self.power,
        };
        self.own_radius().mul(size)
    }

    /// Where a [`EffectKind::Burst`] hits, `k` of [`BURST_CENTRES`]: its own
    /// middle, or -- Judgement's -- a ring of `banked` columns `judgement,
    /// columns stand apart` round it (grown on the majors' curve), starting
    /// along the way she faced. The
    /// renderer draws the columns from this too, so they stand where they
    /// strike.
    pub fn burst_at(&self, k: usize) -> Option<V3> {
        if self.kind != EffectKind::Burst {
            return None;
        }
        if self.slot != crate::moves::dual::JUDGEMENT || self.banked <= 0 {
            return (k == 0).then_some(self.pos);
        }
        let n = self.banked.clamp(1, BURST_CENTRES as i32);
        if k as i32 >= n {
            return None;
        }
        let start = crate::math::atan2_turns(self.dir.z, self.dir.x);
        let turns = start.add(Fx::ratio(k as i32, n));
        let round = V3::from_turns(crate::math::wrap_turns(turns));
        // How far apart they stand is part of how big the spell is, so it
        // grows with the columns themselves: five pillars rather than one
        // blob, from a full bar.
        let apart = t::judgement_apart().mul(crate::dual::major_size(self.power));
        Some(self.pos.add(round.scale(apart)))
    }

    /// Where one of Binary's two stars is this frame: round `home` (her
    /// middle) at `binary, orbit radius`, the two opposite each other, going
    /// round at `binary, turns a second`.
    pub fn star_at(&self, star: usize) -> V3 {
        let turns = t::binary_spin()
            .mul(Fx::from_int(self.age as i32))
            .mul(crate::DT)
            .add(Fx::ratio(star as i32 & 1, 2));
        let round = V3::from_turns(crate::math::wrap_turns(turns));
        self.home.add(round.scale(t::binary_radius()))
    }

    /// The radius before the caster's own power is applied. Split out only
    /// because the two are one multiply and the match is long.
    fn own_radius(&self) -> Fx {
        match self.kind {
            EffectKind::BlackSpike => self.reach,
            EffectKind::FirePillar | EffectKind::FireTornado => self.pillar_volumes().0.radius,
            EffectKind::Bloodletter => t::bloodletter_radius(),
            EffectKind::Grasp => t::grasp_arm_radius(),
            EffectKind::Haemorrhage => t::haemorrhage_radius(),
            EffectKind::GuillotineLotus => t::lotus_blade_radius(),
            EffectKind::LanceBurst => t::lance_burst_radius(),
            // How thick the thrown line is, read off the move's own row -- the
            // dark Lance puts no volume out of its body (`moves::shape` answers
            // `None`), so its `radius` is free to be the one thing about the
            // line that is a size, and it is where a tuner would look for it.
            EffectKind::Tether => self.source().radius,
            EffectKind::JudgementField => t::judgement_field_radius(),
            EffectKind::Pool => self.pool_radius(),
            EffectKind::Embers => self.reach,
            EffectKind::Rough => t::rough_width(),
            EffectKind::Updraft | EffectKind::Downdraft | EffectKind::FireRing => self.reach,
            EffectKind::AirRing => t::air_ring_radius(),
            EffectKind::Quake => t::quake_radius(),
            EffectKind::AirBall | EffectKind::Fountain => self.reach,
            EffectKind::FireCarpet => self.source().radius,
            EffectKind::Nova => self.reach,
            // The Stake in flight is a bolt's width; its row's radius is the
            // area it lands in.
            EffectKind::Nail => t::haemorrhage_radius(),
            EffectKind::Stars => t::binary_star(),
            EffectKind::Abyss => self.source().radius,
            // Set where it is made: a burst and a sigil are as wide as the
            // thing that made them says.
            EffectKind::Burst | EffectKind::Sigil => self.reach,
            EffectKind::ShadowWhirl | EffectKind::ShadowFan => self.source().radius,
            EffectKind::ShadowBurst => self.reach,
            EffectKind::ShadowRing => self.reach,
            EffectKind::Crescent => t::crescent_radius(),
            EffectKind::Shockwave => self.reach,
            EffectKind::Cuts => t::cuts_radius(),
            EffectKind::Javelin => self.source().radius,
            EffectKind::Bear => t::bear_paw(),
            EffectKind::TwinLance => self.source().radius,
            EffectKind::Vise => self.source().radius,
            EffectKind::Thorns => self.reach,
            EffectKind::Lever => self.source().radius,
            EffectKind::Plague => self.reach,
            EffectKind::Vines | EffectKind::Cascade => self.reach,
            EffectKind::Thrall => self.thrall_radius(),
            EffectKind::Heart => t::heart_ground(),
            EffectKind::Surge => self.source().radius,
            // Nothing is tested against it.
            EffectKind::Reaping => self.reach,
            // The head is as thick as the row says.
            EffectKind::ScytheHead => self.source().radius,
            EffectKind::Claw => self.reach,
        }
    }

    // -- The Dual mage's Twin lance -----------------------------------------

    /// **The Twin lance at `age`**: from where it starts to its tip, and its
    /// half-thickness. The tip is out to the far end in `tuning::twin_out`
    /// frames.
    pub fn twin_lance_at(&self, age: u16) -> (V3, V3, Fx) {
        let out = t::twin_out().max(1);
        let along = Fx::ratio((age.saturating_add(1)).min(out) as i32, out as i32);
        let tip = crate::math::lerp3(self.pos, self.home, along);
        (self.pos, tip, self.source().radius)
    }

    /// The lance as the hit is tested, this frame: from the frame it is out
    /// to its far end, for the move's active frames. `None` outside them.
    pub fn twin_lance(&self) -> Option<(V3, V3, Fx)> {
        let first = t::twin_out().max(1) - 1;
        let last = first.saturating_add(self.source().active);
        (self.age >= first && self.age < last).then(|| self.twin_lance_at(self.age))
    }

    // -- The Champion's Bear ------------------------------------------------

    /// **Where the Bear's paw is** `k` frames into its swing: from high over
    /// him, across at an even pace and down ever faster, to `home`, where it
    /// stays. The swing is the last `bear_swing` frames of the wind-up, so it
    /// arrives with his hammer.
    pub fn paw_at(&self, k: u16) -> V3 {
        let swing = t::bear_swing().max(1);
        let along = Fx::ratio(k.min(swing) as i32, swing as i32);
        let from = self.pos.add(V3::new(
            self.dir.x.mul(t::bear_behind()).neg(),
            t::bear_high(),
            self.dir.z.mul(t::bear_behind()).neg(),
        ));
        let down = along.mul(along);
        V3::new(
            from.x.add(self.home.x.sub(from.x).mul(along)),
            from.y.add(self.home.y.sub(from.y).mul(down)),
            from.z.add(self.home.z.sub(from.z).mul(along)),
        )
    }

    /// The bear's shoulder `k` frames into the swing: from where it stands
    /// behind him to where its lunge takes it, short of the paw and over it
    /// by a foreleg.
    pub fn bear_shoulder_at(&self, k: u16) -> V3 {
        let swing = t::bear_swing().max(1);
        let along = Fx::ratio(k.min(swing) as i32, swing as i32);
        let back = t::bear_behind();
        let stands = self.pos.add(V3::new(
            self.dir.x.mul(back).neg(),
            t::bear_stands(),
            self.dir.z.mul(back).neg(),
        ));
        let short = t::bear_arm();
        let struck = self.home.add(V3::new(
            self.dir.x.mul(short).neg(),
            t::bear_shoulder(),
            self.dir.z.mul(short).neg(),
        ));
        crate::math::lerp3(stands, struck, along)
    }

    /// **The Bear's striking foreleg** `k` frames into the swing: from the
    /// shoulder (or partway up the leg) to the paw, and how thick. A capsule.
    pub fn bear_arm_at(&self, k: u16) -> (V3, V3, Fx) {
        let paw = self.paw_at(k);
        let top = crate::math::lerp3(paw, self.bear_shoulder_at(k), t::bear_forearm());
        (top, paw, t::bear_paw())
    }

    /// Is the blow being struck this frame? The hit test runs on it, over the
    /// whole arc ([`Effect::bear_arm_at`], nought to `bear_swing`).
    pub const fn bear_strikes(&self) -> bool {
        self.age == 1
    }

    // -- The Champion's full charges (exploration 0015, C5) -----------------

    /// How far a thrown one -- a crescent, a javelin -- has flown: its speed
    /// times its age, and never past its reach. A javelin that has flown its
    /// reach is resting where it stopped.
    pub fn flown(&self, arena: &Terrain) -> Fx {
        let speed = match self.kind {
            EffectKind::Javelin => t::javelin_speed(),
            _ => t::crescent_speed(),
        };
        let air = speed.mul(Fx::from_int(self.age as i32)).mul(crate::DT);
        crate::water::flown(arena, self.pos, self.dir, air, self.reach)
    }

    /// Where a thrown one's head is this frame.
    pub fn head(&self, arena: &Terrain) -> V3 {
        self.pos.add(self.dir.scale(self.flown(arena)))
    }

    /// A javelin that has stopped and is waiting to be torn out.
    pub fn at_rest(&self, arena: &Terrain) -> bool {
        self.flown(arena).raw() >= self.reach.raw()
    }

    /// The far end of the line the cuts hang on.
    pub fn cuts_end(&self) -> V3 {
        self.pos.add(self.dir.scale(self.reach))
    }

    /// Which of the cuts lands this frame, if one does.
    pub fn cut_now(&self) -> Option<usize> {
        let delay = t::cuts_delay();
        let every = t::cuts_every().max(1);
        if self.age < delay || (self.age - delay) % every != 0 {
            return None;
        }
        let n = ((self.age - delay) / every) as usize;
        (n < t::cuts_count().max(1) as usize).then_some(n)
    }

    /// Is cut `n` the last, which throws up whoever is still in the line?
    pub fn last_cut(n: usize) -> bool {
        n + 1 >= t::cuts_count().max(1) as usize
    }

    /// What cut `n` deals, at the power the cuts were left with.
    pub fn cut_damage(&self, n: usize) -> i32 {
        let raw = if Effect::last_cut(n) {
            t::cuts_last_damage()
        } else {
            t::cuts_damage()
        };
        Fx::from_int(raw).mul(self.power).to_int()
    }

    /// Whether this effect damages on a given frame.
    ///
    /// A field that hit every frame would do sixty times its listed damage a
    /// second, so damage-over-time ticks on a cadence and the number in the
    /// move table is per tick.
    pub fn ticks_now(&self) -> bool {
        let every = t::effect_tick_frames().max(1);
        self.age > 0 && self.age % every == 0
    }

    // -- The two that travel ------------------------------------------------

    /// True once the blade has turned and is on its way home.
    pub fn returning(&self) -> bool {
        self.age as u32 * 2 > self.life as u32
    }

    /// Which pass the blade is on: nought out, one back.
    pub fn pass(&self) -> usize {
        self.returning() as usize
    }

    /// The far end of the blade's throw: where it turns round.
    fn blade_apex(&self) -> V3 {
        self.pos.add(self.dir.scale(self.reach))
    }

    /// Where the blade is this frame.
    ///
    /// Two straight lines with the turn between them, and they are not the same
    /// kind of line. **Out** is the throw: from where it left to the far end of
    /// the reach the crosshair picked, and nothing moves it. **Back** is the
    /// catch: from the far end to [`home`](Effect::home), which is wherever the
    /// caster is *now*, so a mage who walks while the blade is in the air has
    /// it curve after them and arrive in their hand anyway.
    ///
    /// Straight lines rather than a curve on purpose. A thrown blade that eased
    /// in and out would hang at the far end, and hanging is what a *placed*
    /// effect does; this one is meant to read as a single continuous throw
    /// whose only event is the turn.
    ///
    /// **The return is a fraction of the way home rather than a speed**, which
    /// is what makes it arrive on the frame it is supposed to however far the
    /// caster has run. A chase at a fixed speed could be outrun, and then the
    /// ability's failure case would be *moving* -- which is the one thing an
    /// aggressive sustain class has to be able to do. The risk stays where the
    /// design put it: you have to survive the flight, not stand still for it.
    pub fn blade_at(&self) -> V3 {
        let p = self.progress();
        let half = Fx::ratio(1, 2);
        let apex = self.blade_apex();
        if p.raw() <= half.raw() {
            crate::math::lerp3(self.pos, apex, p.mul(Fx::from_int(2)))
        } else {
            crate::math::lerp3(apex, self.home, p.sub(half).mul(Fx::from_int(2)))
        }
    }

    /// Where the Haemorrhage's bolt is this frame: straight out along the line
    /// it was thrown, its whole reach over its whole life.
    pub fn bolt_at(&self) -> V3 {
        self.pos
            .add(self.dir.scale(self.reach.mul(self.progress())))
    }

    /// Where one arm of a Grasp is this frame.
    ///
    /// Along the aim by however far through the throw it is, and off it by a
    /// bulge that is zero at both ends and widest halfway. `4p(1 - p)` is the
    /// cheapest curve with exactly that shape, and it needs no trigonometry, so
    /// the arms are the same on every machine.
    pub fn arm_at(&self, arm: usize) -> V3 {
        let p = self.progress();
        let bulge = Fx::from_int(4).mul(p).mul(Fx::ONE.sub(p));
        let (side, up) = GRASP_CORNERS[arm.min(GRASP_ARMS - 1)];
        let (right, lift) = crate::math::frame_about(self.dir);
        let spread = t::grasp_spread().mul(bulge);
        self.pos
            .add(self.dir.scale(self.reach.mul(p)))
            .add(right.scale(spread.mul(Fx::from_int(side))))
            .add(lift.scale(spread.mul(Fx::from_int(up))))
    }

    // -- The lotus ----------------------------------------------------------

    /// Which of the three parts of a lotus this frame is in, and how far
    /// through that part it is.
    ///
    /// Three parts rather than one curve because they are three different
    /// motions and a player has to be able to tell them apart: the blades
    /// **snap** out, **hang** open, and then **slide** home decelerating. A
    /// single ease over the whole life would blur all three into one breath.
    pub fn lotus_phase(&self) -> LotusPhase {
        self.lotus_phase_at(self.age)
    }

    /// The same question asked of any frame, so the sweep below can ask about
    /// the one just gone without building a second, near-identical `Effect`.
    fn lotus_phase_at(&self, age: u16) -> LotusPhase {
        let erupt = t::lotus_erupt().max(1);
        let hold = t::lotus_hold();
        let back = t::lotus_return().max(1);
        if age < erupt {
            LotusPhase::Erupting(Fx::ratio(age as i32, erupt as i32))
        } else if age < erupt + hold {
            LotusPhase::Held
        } else {
            let through = age - erupt - hold;
            LotusPhase::Returning(Fx::ratio(through.min(back) as i32, back as i32))
        }
    }

    /// How far out a blade is and how far round it has turned, at one age.
    ///
    /// **The two come out together and that is the point.** A blade's path is
    /// one motion -- reach and bearing advancing on the same curve -- so a
    /// spiral is what you get rather than something you add. Split into a
    /// radius here and an angle somewhere else, the two drift apart the first
    /// time either ease is touched.
    ///
    /// Reach is out on a curve that is fastest at the start, because the
    /// eruption is meant to be over before the victim can answer it; home on
    /// the mirror of that, which is what "slowing" means -- the blades come off
    /// full speed and settle into the shadow rather than snapping back.
    ///
    /// The turn is **not** symmetric, and that is the whole difference between
    /// a flower closing and a flower rewinding. Going out a blade turns
    /// `lotus_curl` in the direction it opened. Coming home it turns
    /// `lotus_uncurl` the *other* way, which is more, so it carries on past the
    /// bearing it started from and closes on a spiral of its own instead of
    /// retracing the arm it came out on. See `tuning::lotus_uncurl` for why
    /// that is a hit test and not only a look.
    fn lotus_reach_and_turn(&self, age: u16) -> (Fx, Fx) {
        match self.lotus_phase_at(age) {
            // Full speed on the first frame, arriving at rest.
            LotusPhase::Erupting(p) => {
                let out = crate::math::ease_out(p);
                (out, t::lotus_curl().mul(out))
            }
            LotusPhase::Held => (Fx::ONE, t::lotus_curl()),
            // The reach runs the outward curve backwards; the turn does not.
            // Both are driven off the same `u` so they stay one motion.
            LotusPhase::Returning(p) => {
                let u = crate::math::ease_out(p);
                (
                    Fx::ONE.sub(u),
                    t::lotus_curl().sub(t::lotus_uncurl().mul(u)),
                )
            }
        }
    }

    /// The line one blade swept this frame: where its head was, and where it is.
    ///
    /// **A segment rather than a point, and that is a hit test rather than a
    /// flourish.** The eruption crosses four metres in seven frames and it is
    /// fastest on the first of them, so a head tested as a ball starts the
    /// frame at the shadow's feet and ends it a metre past anybody standing
    /// there -- the one victim the ability is named for is the one it would
    /// miss. A swept line cannot tunnel.
    ///
    /// Both ends are taken around the **current** centre. The shadow's own
    /// motion is not swept, and does not need to be: it moves less than a
    /// blade's own thickness in a frame, so a body it crosses is inside one
    /// end or the other on every frame of the crossing.
    pub fn lotus_span(&self, blade: usize, centre: V3, arena: &Terrain) -> (V3, V3) {
        (
            self.lotus_head(blade, centre, self.age.saturating_sub(1), arena),
            self.lotus_at(blade, centre, arena),
        )
    }

    /// Where one blade is this frame, around a centre the caller supplies.
    ///
    /// **The centre is passed in rather than read from `pos`** because it is
    /// the shadow's live position, and the shadow moves: recall it with the
    /// blades out and the twelve of them are dragged across the arena behind it,
    /// which is most of what the ability is for.
    ///
    /// Each blade leaves on its own twelfth of the circle and keeps turning as
    /// it goes, so the twelve open like petals rather than as spokes of a
    /// wheel -- and they come home turning the other way, past where they
    /// started. See [`Effect::lotus_reach_and_turn`].
    pub fn lotus_at(&self, blade: usize, centre: V3, arena: &Terrain) -> V3 {
        self.lotus_head(blade, centre, self.age, arena)
    }

    /// One blade's head at a given age. The shape of the flower, taking the age
    /// rather than reading `self.age`, so the sweep above can ask for two
    /// frames at once.
    ///
    /// **Flat.** Every blade sits `lotus_height` above the shadow's feet for the
    /// whole of its life: the flower opens, holds and closes in one horizontal
    /// plane. It used to arc up and back down over the eruption, which left the
    /// blade half buried in the floor at exactly the reach where it does the
    /// most work -- see `tuning::lotus_height`.
    fn lotus_head(&self, blade: usize, centre: V3, age: u16, arena: &Terrain) -> V3 {
        let (out, turned) = self.lotus_reach_and_turn(age);
        let bearing =
            Fx::ratio(blade.min(LOTUS_BLADES - 1) as i32, LOTUS_BLADES as i32).add(turned);
        let along = V3::from_turns(bearing);
        let hub = self.lotus_hub(centre);
        let reach = crate::water::run(arena, hub, along, t::lotus_radius().mul(out)).dist;
        V3::new(
            centre.x.add(along.x.mul(reach)),
            hub.y,
            centre.z.add(along.z.mul(reach)),
        )
    }

    /// The middle of the flower: the centre raised into the plane the blades
    /// lie in.
    ///
    /// Exists for the overlay, which draws a spoke from here out to each head.
    /// Asked of the simulation rather than worked out beside the renderer,
    /// because a plane the overlay believes in and a plane the hit test sweeps
    /// are the same plane or the overlay is lying about the thing it is there
    /// to illustrate.
    pub fn lotus_hub(&self, centre: V3) -> V3 {
        V3::new(centre.x, centre.y.add(t::lotus_height()), centre.z)
    }

    /// True once the blades have turned for home.
    pub fn lotus_coming_back(&self) -> bool {
        matches!(self.lotus_phase(), LotusPhase::Returning(_))
    }

    /// Cut the return short and send the blades home now.
    ///
    /// Recalling the shadow reactivates the lotus, which is the combination the
    /// kit is built around: the blades stop hanging and start chasing. It winds
    /// the clock forward to the first frame of the return rather than shortening
    /// the life, so the drag home is always the full `lotus_return`.
    pub fn lotus_send_home(&mut self) {
        let turn = t::lotus_erupt().max(1).saturating_add(t::lotus_hold());
        if self.age < turn {
            self.age = turn;
            self.forget_hits();
        }
    }

    // -- Bookkeeping --------------------------------------------------------

    fn bit(part: usize, victim: usize) -> usize {
        if victim < VICTIMS {
            part * VICTIMS + victim
        } else {
            // A creature past the first: one bit per part each, above every
            // (part, victim) bit the fighters and the first creature can
            // need -- where the second's always were.
            LOTUS_BLADES * VICTIMS + (victim - VICTIMS) * LOTUS_BLADES + part
        }
    }

    /// Has this part already caught this victim?
    /// The bit an Air ball keeps for a body it is carrying: its part nought.
    pub fn carried_bit(victim: usize) -> usize {
        Effect::bit(0, victim)
    }

    pub fn already_hit(&self, part: usize, victim: usize) -> bool {
        self.struck.has(Effect::bit(part, victim))
    }

    /// Mark a victim hit by one part, and say whether it was already.
    pub fn take_hit(&mut self, part: usize, victim: usize) -> bool {
        if self.already_hit(part, victim) {
            return false;
        }
        self.struck.set(Effect::bit(part, victim));
        true
    }

    /// How many different parts have caught this victim.
    pub fn parts_landed(&self, victim: usize, parts: usize) -> usize {
        (0..parts)
            .filter(|part| self.already_hit(*part, victim))
            .count()
    }

    /// Where one bead of a tether is drawn, of [`TETHER_BEADS`] along it.
    ///
    /// From `pos` to `home`, both of which are kept live by
    /// `state::World::step_effects`: `pos` is the caster's hand this frame and
    /// `home` is either the far end of the throw, while the line is still
    /// looking for something, or the thing it caught. So the one way to read
    /// "it took hold" is that the far end stopped being where you aimed and
    /// started being a person.
    pub fn tether_bead(&self, i: usize) -> V3 {
        let last = TETHER_BEADS.saturating_sub(1).max(1);
        crate::math::lerp3(self.pos, self.home, Fx::ratio(i as i32, last as i32))
    }

    /// The column a draft occupies: `reach` wide, from the floor up to
    /// `tuning::draft_height`. A body is in it by its feet.
    pub fn draft_volume(&self) -> Pillar {
        Pillar {
            radius: self.reach,
            bottom: Fx::ZERO,
            top: t::draft_height(),
        }
    }

    // -- The Elementalist on three clicks -----------------------------------

    /// Has this Air ball been let go? Raised, it sits and grows; sent, it rolls
    /// and shrinks. `dir` is zero until the release gives it one.
    pub fn ball_sent(&self) -> bool {
        self.dir != V3::ZERO
    }

    /// The middle of an Air ball: a radius up from the floor point it rolls on.
    pub fn ball_middle(&self) -> V3 {
        V3::new(self.pos.x, self.pos.y.add(self.reach), self.pos.z)
    }

    /// The near and far ends of a Fire carpet's line.
    pub fn carpet_line(&self) -> (V3, V3) {
        (self.pos, self.pos.add(self.dir.scale(self.reach)))
    }

    /// Where one of a carpet's drawn flames is this frame, and how big.
    ///
    /// Each flame rides the line from the near end to the far one over
    /// [`CARPET_FLOW`] frames and starts again, the flames spaced evenly
    /// along it, so the stream moves outward for as long as the carpet hangs.
    /// It swells over the first third of its trip and thins after, the way a
    /// flame pushed along burns out at the end of the push. The widest flame
    /// is the capsule's radius: what is drawn never claims more than what
    /// burns.
    pub fn carpet_flame(&self, part: usize) -> (V3, Fx) {
        let flow = CARPET_FLOW as u32;
        let offset = (part as u32 * flow) / CARPET_FLAMES as u32;
        let along = (self.age as u32 + offset) % flow;
        let share = Fx::ratio(along as i32, flow as i32);
        let (a, b) = self.carpet_line();
        let at = crate::math::lerp3(a, b, share);
        let third = Fx::ratio(1, 3);
        let thins_by = Fx::ratio(3, 4);
        let half = Fx::ratio(1, 2);
        let swell = if share.raw() < third.raw() {
            half.add(share.div(third).mul(half))
        } else {
            Fx::ONE.sub(share.sub(third).div(Fx::ONE.sub(third)).mul(thins_by))
        };
        (at, self.field_radius().mul(swell))
    }

    /// The Fire fountain's wash, as a column standing on its foot.
    pub fn fountain_volume(&self) -> Pillar {
        Pillar {
            radius: self.reach,
            bottom: Fx::ZERO,
            top: t::body_height(),
        }
    }

    /// How far out a ring of fire has raced: its speed times its age.
    pub fn ring_radius(&self) -> Fx {
        let speed = match self.kind {
            EffectKind::ShadowRing => t::shadow_ring_speed(),
            EffectKind::Shockwave => t::shockwave_speed(),
            _ => t::fire_ring_speed(),
        };
        speed
            .mul(Fx::from_int(self.age as i32))
            .mul(crate::DT)
            .min(self.reach)
    }

    /// Which way thrown `blade` flies. The first is the line it was thrown
    /// along; each after it turns off that line by another
    /// `tuning::thrown_spread`: **down** for the Tumble's (about the line's own
    /// level side -- forward and down), **level** for the Fan's, either side
    /// in turn (about the vertical). A Shuriken is one blade on its line.
    pub fn fan_dir(&self, blade: usize) -> V3 {
        use crate::moves::reaver as r;
        if blade == 0 || self.slot == r::SHURIKEN {
            return self.dir;
        }
        if self.slot == r::FAN {
            // Level, alternating sides: 0, +1, -1, +2, -2.
            let step = blade.div_ceil(2) as i32;
            let side = if blade % 2 == 1 { step } else { -step };
            let turn = t::thrown_spread().mul(Fx::from_int(side));
            let (c, s) = (crate::fixed::cos_turns(turn), crate::fixed::sin_turns(turn));
            return V3::new(
                self.dir.x.mul(c).sub(self.dir.z.mul(s)),
                self.dir.y,
                self.dir.x.mul(s).add(self.dir.z.mul(c)),
            )
            .normalized();
        }
        let (side, _) = crate::math::frame_about(self.dir);
        let side = if side == V3::ZERO {
            V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)
        } else {
            side
        };
        let below = side.cross(self.dir).normalized();
        // Whichever of the two perpendiculars points down.
        let below = if below.y.raw() > 0 {
            below.scale(Fx::ONE.neg())
        } else {
            below
        };
        let turn = t::thrown_spread().mul(Fx::from_int(blade as i32));
        self.dir
            .scale(crate::fixed::cos_turns(turn))
            .add(below.scale(crate::fixed::sin_turns(turn)))
            .normalized()
    }

    /// Where thrown `blade` is this frame: out along its own line by
    /// how far through its flight it is. A function of age, like every other
    /// thrown thing here.
    pub fn fan_blade_at(&self, blade: usize, arena: &Terrain) -> V3 {
        let dir = self.fan_dir(blade);
        let end = self.pos.add(dir.scale(self.reach));
        let far = if crate::water::under(arena, self.pos, end).raw() <= 0 {
            self.reach.mul(self.progress())
        } else {
            // Under water: at the blade's own pace through its own water.
            let air = t::thrown_speed()
                .mul(Fx::from_int(self.age as i32))
                .mul(crate::DT);
            crate::water::flown(arena, self.pos, dir, air, self.reach)
        };
        self.pos.add(dir.scale(far))
    }

    /// Where the `i`th of the ring's drawn pieces sits, on its live radius.
    pub fn ring_piece(&self, i: usize) -> V3 {
        let turn = Fx::ratio(i as i32, RING_PIECES as i32);
        let r = self.ring_radius();
        V3::new(
            self.pos.x.add(crate::fixed::cos_turns(turn).mul(r)),
            self.pos.y,
            self.pos.z.add(crate::fixed::sin_turns(turn).mul(r)),
        )
    }

    /// Where the `i`th piece of a stretch of rough terrain lies: evenly along
    /// the line from its start to its end.
    pub fn rough_bead(&self, i: usize) -> V3 {
        let last = ROUGH_BEADS.saturating_sub(1).max(1);
        let end = self.pos.add(self.dir.scale(self.reach));
        crate::math::lerp3(self.pos, end, Fx::ratio(i as i32, last as i32))
    }

    /// Is a body standing at `pos` on this stretch of rough terrain?
    ///
    /// Flat distance from the line, against the ground's width plus the body's
    /// own -- the same measure every other hit on the floor uses. Only a body
    /// on the floor: broken ground is felt through the feet, and jumping
    /// clears it the way it clears a churning stone.
    pub fn roughens(&self, pos: V3, grounded: bool, body_radius: Fx) -> bool {
        if !grounded {
            return false;
        }
        let end = self.pos.add(self.dir.scale(self.reach));
        let foot = V3::new(pos.x, self.pos.y, pos.z);
        crate::math::segment_gap(self.pos, end, foot, foot).raw()
            <= t::rough_width().add(body_radius).raw()
    }

    /// Forget everyone hit so far, so the next pass starts clean.
    pub fn forget_hits(&mut self) {
        self.struck.clear();
        self.drank.clear();
    }

    // -- Essence pools -----------------------------------------------------

    /// A pool of `volume`, spilled on the floor at `at` by `owner`.
    ///
    /// `slot` is the move that spilled it, kept for the same reason every
    /// effect keeps one: a reader asking what made this is answered from the
    /// table rather than from a copy.
    /// **Wind that has caught fire** (2026-10-18): an Air ball, an Updraft or
    /// a Downdraft that has touched fire -- any of hers, or a lit stone --
    /// burns what it holds, and is drawn as fire. Kept in a bit of `banked`
    /// well above the Downdraft's one-per-stone bits, rather than a field of
    /// its own, because every effect slot pays for a field and the snapshot
    /// is capped.
    pub const fn lit(&self) -> bool {
        self.banked & WIND_LIT != 0
    }

    /// Set this wind alight. See [`Effect::lit`].
    pub fn catch_fire(&mut self) {
        self.banked |= WIND_LIT;
    }

    /// Fissure's surge, from `from` along `dir` for `reach`, carrying the
    /// stone `stone` (as `aim::Contact::Stone` counts them; `None` for no
    /// stone), struck at `share` of a full hold. It lives as long as its run
    /// takes at `tuning::surge_speed`, and one frame more.
    #[allow(clippy::too_many_arguments)]
    pub fn surge(
        owner: u8,
        class: Class,
        slot: u8,
        from: V3,
        dir: V3,
        reach: Fx,
        stone: Option<usize>,
        share: Fx,
    ) -> Effect {
        let mut e = Effect::cast(EffectKind::Surge, owner, class, slot, from, dir, reach);
        e.life = frames_to(reach, t::surge_speed()).saturating_add(1).max(2);
        e.banked = stone.map_or(0, |i| i as i32 + 1);
        e.power = share;
        e
    }

    /// Where a surge's front is this frame: `age` frames of its speed along
    /// its line, and no further than its end.
    pub fn surge_front(&self) -> V3 {
        self.surge_front_at(self.age)
    }

    /// [`Effect::surge_front`] at another age: the frame before is how far it
    /// moved, which is what it carries a body by.
    pub fn surge_front_at(&self, age: u16) -> V3 {
        let run = t::surge_speed().mul(DT).mul(Fx::from_int(age as i32));
        self.pos.add(self.dir.scale(run.min(self.reach)))
    }

    pub fn pool(owner: u8, class: Class, slot: u8, at: V3, volume: i32) -> Effect {
        Effect {
            kind: EffectKind::Pool,
            owner,
            class,
            slot,
            pos: at,
            dir: V3::ZERO,
            age: 0,
            life: u16::MAX,
            struck: Struck::EMPTY,
            drank: Drank::EMPTY,
            reach: Fx::ZERO,
            home: at,
            banked: volume,
            power: Fx::ONE,
        }
    }

    /// **Is this the world's blood** (2026-11-04) -- a pool the floor, a
    /// wall or a critter bled where her scythe cut it, rather than a body's?
    /// A pool for a spike to raise like any of hers, and nothing for her to
    /// drink: the heal stays a refund. Marked by a power of nought, which no
    /// pool otherwise has.
    pub fn is_world_blood(&self) -> bool {
        self.is_a_pool() && self.power.raw() == 0
    }

    /// Is this a thrall -- blood on legs?
    pub const fn is_a_thrall(&self) -> bool {
        matches!(self.kind, EffectKind::Thrall)
    }

    /// **Does this lay the Blood mage's ground where it is put?** What she
    /// puts on the floor -- a spike or an eruption, a Stake's landing, a
    /// field of thorns, the vines, a burst of thorns -- does, on its first
    /// frame; the moves that drag or plant ground do not
    /// (`moves::blood::lays_ground`). See `state::World::lay_touch`.
    pub fn touches_the_floor(&self) -> bool {
        matches!(self.class, crate::class::Class::BloodMage)
            && (self.owner as usize) < crate::state::MAX_PLAYERS
            && crate::moves::blood::lays_ground(self.slot)
            && matches!(
                self.kind,
                EffectKind::BlackSpike | EffectKind::Nova | EffectKind::Plague | EffectKind::Vines
            )
    }

    /// Is this one of her hearts?
    pub const fn is_a_heart(&self) -> bool {
        matches!(self.kind, EffectKind::Heart)
    }

    /// How wide a thrall stands: its stain's width.
    pub fn thrall_radius(&self) -> Fx {
        t::body_radius().mul(self.pool_share())
    }

    /// How tall it stands: its stain's height.
    pub fn thrall_height(&self) -> Fx {
        t::body_height().mul(self.pool_share())
    }

    /// How much of her ground a stain standing holds: its own column and
    /// `tuning::ground_stain_spread` round it.
    pub fn stain_ground(&self) -> Fx {
        self.pool_radius().add(t::ground_stain_spread())
    }

    /// Does a blow of this spill nothing? **An eruption out of a stain** --
    /// it spends the blood it came out of -- so the same spot hit again runs
    /// out rather than growing (2026-10-13). The critters' and the bleed's
    /// paths ask the same.
    ///
    /// **The Black spike spills nothing at all** (2026-10-19): it is the
    /// finisher of a bleed, not a way to lay the stains it then sets off, so
    /// a spike on one spot no longer feeds the next one there.
    pub const fn spills_nothing(&self) -> bool {
        matches!(self.kind, EffectKind::BlackSpike)
            && (self.banked == 1
                || self.banked >= crate::state::SPIKE_SCALED
                || (matches!(self.class, Class::BloodMage)
                    && self.slot == crate::moves::blood::BLACK_SPIKE))
    }

    /// Is this an eruption -- out of a stain, out of a spike's blow, or a
    /// Crimson cascade's -- that **spreads out** over
    /// `tuning::erupt_spread` frames rather than appearing whole?
    pub const fn spreads(&self) -> bool {
        matches!(self.kind, EffectKind::BlackSpike)
            && (self.banked == crate::state::SPIKE_ERUPTION
                || self.banked >= crate::state::SPIKE_SCALED)
    }

    pub const fn is_a_pool(&self) -> bool {
        matches!(self.kind, EffectKind::Pool)
    }

    /// How much blood is in it. What a drink takes from and what the drain
    /// takes off.
    pub const fn pool_volume(&self) -> i32 {
        self.banked
    }

    /// How much of a body this pool is, nought to one: a full figure at
    /// `tuning::pool_full` of essence, never less than `tuning::pool_least`.
    /// It shrinks as it drains, and the renderer draws it more solid the more
    /// is left -- which is the whole of how a pool is read.
    pub fn pool_share(&self) -> Fx {
        Fx::ratio(self.banked.clamp(0, t::pool_full()), t::pool_full()).max(t::pool_least())
    }

    /// How wide the figure is: a body's radius, by its share.
    pub fn pool_radius(&self) -> Fx {
        t::body_radius().mul(self.pool_share())
    }

    /// How tall it stands: a body's height, by its share.
    pub fn pool_height(&self) -> Fx {
        t::body_height().mul(self.pool_share())
    }

    /// The column a pool is tested as: a shadowy figure standing on the floor
    /// where the blood was spilled, a body's size at most and shrinking as it
    /// drains. Drawn at exactly this.
    pub fn pool_slab(&self) -> Pillar {
        Pillar {
            radius: self.pool_radius(),
            bottom: Fx::ZERO,
            top: self.pool_height(),
        }
    }

    /// Is a body standing at `at` -- a pair of feet, the centre of a hit --
    /// touching this figure? A body's radius of slack, so *in* a pool means
    /// against it, not inside a column narrower than a foot.
    pub fn covers(&self, at: V3) -> bool {
        let flat = V3::new(at.x.sub(self.pos.x), Fx::ZERO, at.z.sub(self.pos.z)).flat_len();
        flat.raw() <= self.pool_radius().add(t::body_radius()).raw()
            && at.y.raw() >= self.pos.y.sub(self.pool_height()).raw()
            && at.y.raw() <= self.pos.y.add(self.pool_height()).raw()
    }

    /// How much this pool loses this frame: `tuning::pool_drain` a second,
    /// spread over the frames by the same integer trick the grey fade uses, so
    /// a second of draining is exactly the rate whatever the rounding did in
    /// between.
    pub fn pool_drained_this_frame(&self) -> i32 {
        let rate = t::pool_drain().max(0);
        let hz = crate::TICK_HZ as i32;
        let k = (self.age as u32 % crate::TICK_HZ) as i32;
        rate * (k + 1) / hz - rate * k / hz
    }

    /// Has this effect already drunk from the pool in `slot`? A blade crossing
    /// pools on its way home drinks from each one once.
    pub fn drank_from(&self, slot: usize) -> bool {
        self.drank.has(slot)
    }

    pub fn mark_drank(&mut self, slot: usize) {
        self.drank.set(slot.min(MAX_EFFECTS - 1));
    }

    /// Who a tether has hold of, if anything.
    ///
    /// The hit mask is doing double duty here and it is the right field for it:
    /// a tether has one part and catches one body, so "who has this part hit"
    /// and "who is on the end of the line" are the same question. No extra
    /// field on an effect that is copied on every rollback frame, and nothing
    /// to keep in step with the mask.
    ///
    /// Fighters only. The creature is caught by the line's first pass like
    /// anything else, but nothing holds a Ridgeback on a leash.
    pub fn caught(&self) -> Option<usize> {
        (0..crate::state::MAX_PLAYERS).find(|i| self.already_hit(0, *i))
    }

    // -- The scythe's head (2026-11-04) -------------------------------------

    /// What the scythe's head is doing: the low byte of `banked`.
    pub const fn head_state(&self) -> Head {
        Head::of_code(self.banked & 0xff)
    }

    /// How many frames it has been doing it: the rest of `banked`.
    pub const fn head_for(&self) -> u16 {
        (self.banked >> 8) as u16
    }

    /// Set what the head is doing, from its first frame of it.
    pub fn set_head(&mut self, head: Head) {
        self.banked = head.code();
    }

    /// One more frame of what the head is doing.
    pub fn hold_the_head(&mut self) {
        let frames = self.head_for().saturating_add(1) as i32;
        self.banked = (self.banked & 0xff) | (frames << 8);
    }

    /// Is this a scythe's head holding on to something?
    pub fn is_a_head_holding(&self) -> bool {
        self.kind == EffectKind::ScytheHead && self.head_state().holds()
    }
}

/// Which part of its life a Guillotine lotus is in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LotusPhase {
    /// Blades racing outward, with the fraction of the way through the burst.
    Erupting(Fx),
    /// Open, and still.
    Held,
    /// Chasing the shadow home, with the fraction of the way through the drag.
    Returning(Fx),
}

/// One cylindrical slab of a pillar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pillar {
    pub radius: Fx,
    pub bottom: Fx,
    pub top: Fx,
}

impl Pillar {
    /// Whether a fighter standing at `pos` with the given body is inside.
    ///
    /// Flat distance against the radius, and a vertical overlap test against
    /// the slab — which is the one place in the game where height genuinely
    /// decides a hit, and the reason a pillar can be jumped over while a sword
    /// cannot be ducked.
    pub fn contains(&self, centre: V3, pos: V3, body_radius: Fx, body_height: Fx) -> bool {
        let flat = V3::new(pos.x.sub(centre.x), Fx::ZERO, pos.z.sub(centre.z)).flat_len();
        if flat.raw() > self.radius.add(body_radius).raw() {
            return false;
        }
        let feet = pos.y;
        let head = pos.y.add(body_height);
        head.raw() >= centre.y.add(self.bottom).raw() && feet.raw() <= centre.y.add(self.top).raw()
    }
}

fn lerp(from: Fx, to: Fx, at: Fx) -> Fx {
    from.add(to.sub(from).mul(at))
}

/// How big an Air ball is after `held` frames of a hold whose longest is `cap`.
///
/// From the tap's radius to the full one, straight: a ball grows at a steady
/// rate while she holds it, which is what makes its size a readable clock.
pub fn ball_radius_after(held: u16, cap: u16) -> Fx {
    let tap = t::air_ball_radius_tap();
    let full = t::air_ball_radius_full();
    let share = Fx::ratio(held.min(cap) as i32, cap.max(1) as i32);
    tap.add(full.sub(tap).mul(share))
}

/// How fast an Air ball of this radius rolls.
///
/// **The speed follows the size it is now**, not the size it was let go at,
/// so a ball slows as it shrinks: it peters out rather than stopping dead.
/// Between the tap's radius and the full one it runs from the tap's speed to
/// the full speed; below the tap's radius it slows in proportion, to nothing.
/// A bigger ball therefore goes faster *and* lasts longer, and how far it gets
/// grows with roughly the square of how big it was let go.
pub fn ball_speed(radius: Fx) -> Fx {
    let tap = t::air_ball_radius_tap();
    let full = t::air_ball_radius_full();
    let (slow, fast) = (t::air_ball_speed_tap(), t::air_ball_speed_full());
    if radius.raw() <= 0 {
        return Fx::ZERO;
    }
    if radius.raw() < tap.raw() {
        return slow.mul(radius.div(tap));
    }
    let span = full.sub(tap);
    if span.raw() <= 0 {
        return fast;
    }
    let share = radius.sub(tap).div(span).min(Fx::ONE);
    slow.add(fast.sub(slow).mul(share))
}

/// Frames to cover `reach` at `speed`, at least one.
fn frames_to(reach: Fx, speed: Fx) -> u16 {
    let speed = speed.max(Fx::ONE);
    reach
        .div(speed)
        .div(crate::DT)
        .to_int()
        .clamp(1, u16::MAX as i32) as u16
}
