//! The colours of an arena's surfaces, and the one bright colour that ties
//! them together.
//!
//! ## The problem with being accurate
//!
//! Ten materials used to name ten colours, once, for the whole game: grass was
//! `[0.20, 0.30, 0.16]` everywhere, stone `[0.30, 0.34, 0.40]` everywhere. Both
//! are roughly right about what grass and stone look like, and together they
//! make a picture that looks like nothing in particular -- a set of plausible
//! objects that happen to share a frame. Pushing *further* toward accuracy
//! makes it worse rather than better: at a certain point the eye starts reading
//! the picture as a photograph of something, notices everything that is not
//! quite a photograph, and the whole thing lands in the uncanny valley.
//!
//! ## What a painter does instead
//!
//! Two things, and neither of them is accurate.
//!
//! **Everything is pulled toward the colour of the light.** A green field at
//! sunset is not green-plus-a-sunset, it is a *warm* green, because the only
//! light landing on it is warm. Rotating every surface's hue partway toward the
//! light's own hue is what makes a set of unrelated objects read as a set of
//! objects **in one place**, and it is the single cheapest thing you can do to
//! a palette. Here it is [`Palette::unify`].
//!
//! **One colour is chosen to be wrong.** A bright hue, deliberately far from
//! the light, laid along edges and on the crests of things. It does not
//! describe anything -- nothing in the world is that colour -- and that is what
//! makes it read as a decision rather than as a rendering. Because it appears
//! on *every* object, unrelated objects end up sharing a colour, which is the
//! same unifying trick from the other end. Here it is [`Palette::accent`], and
//! what puts it on an edge is `crate::edge`.
//!
//! ## Why it is derived
//!
//! An arena already names the colour of its air, in `crate::skies`. The light
//! in an arena is the same light that makes its sky, so the palette follows
//! from the sky and nothing has to be chosen twice: a new arena gets a sky, and
//! gets a palette with it. [`Palette::under`] is that derivation, and the loop
//! is the one in [`crate`]: derive, look, tweak, fold back.

use crate::Sky;
use crate::tint::{self, Lch};
use sim::arena::{ArenaId, Material};

/// How an arena's surfaces are coloured.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// The colour of the light here. Everything is pulled partway toward it.
    pub light: [f32; 3],
    /// The bright, deliberately wrong hue. Saturated, for small marks that are
    /// meant to be noticed.
    pub accent: [f32; 3],
    /// The same hue as a **pastel**, and the one that actually gets used on
    /// most surfaces.
    ///
    /// The structure this whole module is after: a rich, fairly flat base, and
    /// then pastels and tints laid over it to bring it to life. Those are two
    /// different jobs and they want two different colours. A saturated accent
    /// run along every edge in the arena is not a highlight, it is a second
    /// base colour fighting the first; a pale one reads as light falling on the
    /// thing, which is what a highlight is.
    pub sheen: [f32; 3],
    /// **What fills a shadow**, which is not black.
    ///
    /// Nothing in daylight is ever lit by one light. The sun is one; the whole
    /// sky is the other, and the sky is a different colour, so the shadowed
    /// side of a rock is not a darker version of its lit side -- it is a
    /// *bluer* one. That is why a shadow painted as plain darkness looks dead
    /// and a shadow painted in the complement looks like a photograph of a real
    /// afternoon.
    ///
    /// So this is the sky's own colour overhead, which is exactly what is
    /// shining into every shadow in the arena, and the game hands it straight
    /// to the ambient light. Under a warm dawn the shadows come out violet;
    /// under a blue midday, a deeper blue. Nothing had to be chosen.
    pub shade: [f32; 3],
    /// How far a surface is turned toward the light's hue, 0 to 1. Zero is ten
    /// materials that have never met; one is a monochrome.
    pub unify: f32,
    /// **How much a tall thing seen from a long way is shaded down its
    /// height** (0 none, 1 the full gradient): the Underfall's falls and
    /// stems, which stand in a basin whose floor is in shade and whose upper
    /// air is lit. Zero for every arena but a sky that fogs near
    /// ([`Sky::fog_from`]), so no other arena's falls change. See
    /// [`Palette::down_the_height`].
    pub height_tone: f32,
}

/// How far toward the light, when nothing says otherwise.
///
/// Enough to make a frame hang together and not enough to stop grass being
/// green -- and grass has to stay green, because a player reads the floor at a
/// glance to know what they are standing on.
///
/// It came down from a quarter once the shadows were a colour. A hue rotation
/// and a complementary fill light do the same job from opposite ends, and
/// paying for both leaves nothing: the Gulf's islands went through a rotation
/// toward a peach dawn and then under a violet sky, and arrived as sage.
pub const UNIFY: f32 = 0.15;

/// The lightness every surface is mapped into.
///
/// **Wide, because it is a guard rail and not a decision.** It was a narrow
/// remap when these colours were three floats written by hand and somebody had
/// to stop them being silly. They come from a balanced palette now, where how
/// light a shade is *is* the choice being made, and squeezing snow and sand
/// into the same narrow band threw that choice away and made them the same
/// colour. All this does now is catch something absurd.
///
/// Two tweaks folded back into this one constant, and the second is the more
/// useful. Wide, not narrow: the first version squeezed all ten materials into
/// a third of the scale and gave ten shades of the same thing. And **lower than
/// it looks**: these are albedo, and the light adds roughly a third of the
/// scale on top of them, so a band that looks right on a sheet of raw swatches
/// is a band that arrives on screen past the tonemapper's knee with its
/// differences flattened out. Pastel is what the player sees, which is this
/// band *plus the sun* -- see [`lit`], which is what the sheet draws.
///
/// The floor of this range is the number that does the most work. Under the old
/// palette half the materials sat below 0.45, which is where a colour stops
/// being a colour and starts being a dark shape -- and a picture made of dark
/// shapes under a bright sky reads as a silhouette test, not as a place.
pub const BAND: (f32, f32) = (0.30, 0.90);

/// The most colour a surface may have.
///
/// A single number, and it used to be tied to the accent's own chroma on the
/// reasoning that the one colour meant to be noticed should be the most
/// saturated thing in frame. That rule cost more than it was worth twice: an
/// arena whose accent landed on a hue the palette keeps quiet -- the teals and
/// cyans are a third less colourful than the greens -- pulled every surface in
/// that arena down with it, and the Gulf's grass islands came out as mint.
///
/// What makes an accent read is that it is a *different hue*, laid where
/// nothing else is: along an edge, on a crest. A designer would put a vivid
/// green field under a teal rim without hesitating. So the ceiling is just a
/// ceiling now, and the accent keeps its job by placement.
///
/// Pastel is high lightness **with colour still in it**, so there is a floor as
/// well as a ceiling. The ceiling keeps a bright surface from competing with
/// the accent, which has to be the loudest thing in the frame or it is not an
/// accent.
pub const CHROMA: (f32, f32) = (0.060, 0.225);

/// How much darker the foot of a tall thing is than its top, at full
/// [`Palette::height_tone`] (see [`Palette::down_the_height`]).
pub const HEIGHT_FOOT: f32 = 0.38;

/// What a face that only the ambient lights is multiplied by
/// ([`Palette::bounce`]), in the green channel; and a top, which the fill
/// light reaches as well.
pub const BOUNCE_FACE: f32 = 20.0;
pub const BOUNCE_TOP: f32 = 8.0;
/// How much of the shade's cast the bounce takes out, 0 to 1.
pub const BOUNCE_CAST: f32 = 0.85;
/// And for a top, which the fill light has already tinted: less, or the
/// weathered rock turns to sand.
pub const BOUNCE_CAST_TOP: f32 = 0.45;

/// The most any channel of a splash's colour is: foam, never pure white.
pub const SPLASH_MOST: f32 = 1.0;
/// The pale blue-white foam and spray are drawn toward.
pub const SPLASH_PALE: [f32; 3] = [0.90, 0.97, 1.0];
/// What the foot of a tongue is multiplied by (linear): the water's blue.
pub const SPLASH_FOOT: [f32; 3] = [0.50, 0.72, 0.94];
/// The share of a splash face's light that does not depend on which way it
/// looks: facets differ by no more than the rest of it.
pub const SPLASH_AMBIENT: f32 = 0.84;

/// **What [`Palette::bounce`] says**: the albedo multiplier (each channel at
/// or under one) and the gain the shader puts on the ambient term alone. A
/// gain of one is no lift, which is what every other surface has.
#[derive(Clone, Copy, Debug)]
pub struct Bounce {
    pub tint: [f32; 3],
    pub gain: f32,
}

impl Palette {
    /// The palette under a sky.
    ///
    /// The light is the air's own colour. The accent is **0.42 of a turn** from
    /// it: not the exact opposite, which pairs with anything and therefore says
    /// nothing, but far enough that it can never be mistaken for more of the
    /// same light. Over a warm dawn that lands in the violets; over a blue
    /// midday, in the corals.
    pub fn under(sky: &Sky) -> Palette {
        // The *hue* of the light is what unifies a palette; its lightness is
        // the sky's business. A cave's sky is nearly black on purpose, and
        // taken literally it would give the cave no light to be under at all,
        // so the lightness is lifted to somewhere a surface could live.
        let light = Lch::of(sky.resolved().horizon);
        let light = Lch {
            l: light.l.max(0.56),
            c: light.c.max(0.02),
            ..light
        };
        // **A whole family, chosen by hue.** The accent wants to be far round
        // the wheel from the light, and rather than computing a colour at that
        // bearing, this takes the nearest family of the borrowed palette and
        // uses it: the accent is its mid shade and the pastel is its pale one.
        //
        // That is better than arithmetic twice over. The two are a pair
        // somebody designed to go together, rather than one colour and a
        // washed-out copy of it. And it cannot land on a colour nobody
        // approved -- an accent worked out from an angle is only as good as
        // what sRGB happens to hold at that angle, and the hues where it holds
        // least are exactly the ones that came out muddy.
        let family = crate::swatch::nearest(light.h + 0.42);
        let accent = family.at(crate::swatch::S500);
        Palette {
            light: light.rgb(),
            accent,
            sheen: family.at(crate::swatch::S100),
            shade: {
                // The sky overhead, made usable as a light: its hue and a good
                // deal of its colour, at a lightness an ambient term wants.
                // **Light, despite being the shadow colour.** This is an
                // irradiance, not a shadow: the engine multiplies it by the
                // ambient brightness, so its lightness is how much sky gets in
                // rather than how dark the shadow ends up. Taken literally from
                // the zenith it came out near black, and every shaded face in
                // the arena went to navy -- rich, and unreadable.
                let z = Lch::of(sky.resolved().zenith);
                Lch::new(0.66, z.c.clamp(0.075, 0.115), z.h).rgb()
            },
            unify: UNIFY,
            height_tone: if sky.fog_from > 0.0 { 1.0 } else { 0.0 },
        }
    }

    /// **A tall thing's colour at a height**: `f` runs 0 at its foot to 1 at
    /// its top. The top keeps the colour it was given, the foot is
    /// [`HEIGHT_FOOT`] of it darker (scaled by [`Palette::height_tone`]), and
    /// between the two it eases, so a fall or a stem is one light-to-dark
    /// gradient rather than a flat tone a row -- the depth cue a kilometre of
    /// air otherwise has nothing to hang on. Never above the colour given.
    pub fn down_the_height(&self, rgb: [f32; 3], f: f32) -> [f32; 3] {
        let t = f.clamp(0.0, 1.0);
        let ease = t * t * (3.0 - 2.0 * t);
        let k = 1.0 - self.height_tone * HEIGHT_FOOT * (1.0 - ease);
        rgb.map(|v| (v * k).clamp(0.0, 1.0))
    }

    /// **The light a rock in the shade is not given**: what `forms::ledge`
    /// and the Lip's face are drawn through.
    ///
    /// The way down and the Lip's face stand under the Shelf, where the key
    /// never reaches (the lid shades everything on the dry side of the rent),
    /// and face the open basin, away from the fill light, which stands behind
    /// the cliff: so all that lights them is the ambient term, 130 against the
    /// sun's 11 000, in the shade's own blue. Measured (2026-12-08): a face
    /// whose albedo was white drew as `(22, 39, 60)`, so every albedo the
    /// palette has drew as near-black, and a top, which the fill reaches, was
    /// seven times brighter. Albedo cannot repair that -- it stops at one --
    /// so the rock is lent the light the shade lacks: the basin's bounce, a
    /// sunlit lake and shore under a bright sky, which an ambient of one flat
    /// colour has no way to say.
    ///
    /// **It is carried apart from the colour** ([`Bounce`]): the colour stays
    /// a true albedo, at or under one, tinted warm to take the shade's blue
    /// out ([`BOUNCE_CAST`] of the way, so the rock is cool rather than
    /// blue); the gain is a scalar the shader multiplies into **the ambient
    /// term only** (`paint.wgsl`, the vertex alpha), so a sun shaft that does
    /// land on the rock lights it as it would any rock, and burns nothing.
    ///
    /// `up` is how much the surface looks at the sky, 0 (a face, which only
    /// the ambient reaches) to 1 (a top, which the fill also lights, and so
    /// takes [`BOUNCE_TOP`] and less of the cast).
    pub fn bounce(&self, up: f32) -> Bounce {
        let amb = tint::linear(self.shade);
        let up = up.clamp(0.0, 1.0);
        let lift = BOUNCE_FACE + (BOUNCE_TOP - BOUNCE_FACE) * up;
        let reference = amb[1].max(1e-3);
        let cast = BOUNCE_CAST + (BOUNCE_CAST_TOP - BOUNCE_CAST) * up;
        let g = amb.map(|a| lift * (reference / a.max(1e-3)).powf(cast));
        let top = g[0].max(g[1]).max(g[2]);
        Bounce {
            tint: g.map(|v| v / top),
            gain: top,
        }
    }

    /// **Any colour, brought into this arena's scheme.**
    ///
    /// Three steps, in order: the colour itself says *what the thing is*, the
    /// band says *how bright everything here is*, and the pull toward the light
    /// says *where it is*. The order matters -- turn first and the greens have
    /// gone before you ever cap them.
    ///
    /// This takes a colour rather than a material on purpose. An arena's props
    /// name their own colours (a cairn, moss, an egg, a banner), and so will
    /// whatever somebody adds next; putting all of them through here means a
    /// colour written anywhere joins the scheme without anybody remembering to
    /// make it. A dressing that has to be re-tuned per arena is the long-term
    /// effort this whole crate exists to avoid.
    pub fn surface(&self, rgb: [f32; 3]) -> [f32; 3] {
        let own = Lch::of(rgb);
        // Held, not remapped. The colour arrives from a palette somebody has
        // already balanced (`crate::swatch`), so its lightness and its chroma
        // *are the decision* -- a grey family is grey on purpose and a green
        // family is loud on purpose. Stretching every material to one chroma
        // ceiling and one lightness band threw all of that away and produced
        // colours nobody picked: bare earth came out as olive that way, which
        // is the whole reason there is a borrowed palette now. These two lines
        // are a guard rail, and on a well-chosen swatch they do nothing.
        let held = Lch {
            l: own.l.clamp(BAND.0, BAND.1),
            c: own.c.min(CHROMA.1),
            h: own.h,
        };
        glaze(held, Lch::of(self.light), self.unify).rgb()
    }

    /// What a material looks like in this arena.
    pub fn of(&self, material: Material) -> [f32; 3] {
        self.surface(local(material))
    }

    /// A colour with the pastel laid over it, `amount` of the way: what an edge
    /// or a crest gets.
    ///
    /// Blended in Oklab rather than added, unlike the sky's glow: this is paint
    /// on a surface, not light arriving at the eye, and paint replaces what was
    /// under it.
    pub fn accented(&self, base: [f32; 3], amount: f32) -> [f32; 3] {
        tint::mix(base, self.sheen, amount.clamp(0.0, 1.0))
    }
}

/// A surface with a little of the light's own colour laid over it, keeping its
/// value.
///
/// **A glaze, not a rotation.** Turning a hue toward the light's hue walks the
/// colour along the wheel through every hue in between, and the hues in between
/// belong to nobody: a warm brown turned a seventh of the way toward a pale
/// cyan sky goes through olive, which is how the proving ground's floor came
/// out looking like something off a hospital wall. A glaze is what a painter
/// actually does -- a thin wash of one colour over everything -- and it cannot
/// invent a hue that is not already at one end of it.
///
/// **Across the wheel, not around it, and at the surface's own strength.** Two
/// ways of getting this wrong, both tried:
///
/// Turning the hue *angularly* toward the light walks the colour through every
/// hue in between, and the hues in between belong to nobody -- a warm brown
/// turned a seventh of the way toward a pale cyan sky goes through olive, which
/// is how the proving ground's floor came out looking like something off a
/// hospital wall. Moving in a straight line across the colour circle instead
/// goes from brown toward *less brown*, never through green.
///
/// Mixing with the light's actual colour washes everything out, because a sky
/// is nearly white and fifteen percent of nearly white takes a surprising
/// amount of the colour out of anything. A painter does not glaze with white;
/// a glaze is a thin layer of a *saturated* transparent pigment. So the target
/// is the light's hue carrying the surface's own chroma, and what moves is only
/// which way round the circle the colour points.
///
/// The value is put back untouched either way: lightness here is the palette's
/// decision about how dark a thing is, and a glaze is only allowed to change
/// what colour it is.
fn glaze(own: Lch, light: Lch, amount: f32) -> Lch {
    use std::f32::consts::TAU;
    let t = amount.clamp(0.0, 1.0);
    let at = |h: f32| (own.c * (h * TAU).cos(), own.c * (h * TAU).sin());
    let (ax, ay) = at(own.h);
    let (bx, by) = at(light.h);
    let (x, y) = (ax + (bx - ax) * t, ay + (by - ay) * t);
    Lch {
        l: own.l,
        c: (x * x + y * y).sqrt(),
        h: (y.atan2(x) / TAU).rem_euclid(1.0),
    }
}
/// **What a surface of this colour will actually look like on screen**, lit by
/// a sun, facing it.
///
/// A palette is albedo -- *what fraction of the light this bounces* -- and
/// nobody ever sees albedo. A sheet of swatches that shows albedo is a sheet of
/// numbers that are not the picture, and tuning against it produces exactly the
/// mistake it produced here: a set of colours that look bright and distinct on
/// the sheet, and come out on screen as a white wash with the differences
/// crushed out of them.
///
/// Crushed is the word. The renderer multiplies albedo by the light and then
/// **tonemaps**, which is a curve that flattens out at the top so a bright
/// picture does not clip. Two albedos a step apart low down stay a step apart;
/// two albedos a step apart high up arrive almost on top of each other. Half a
/// palette living above the knee is half a palette the player cannot tell
/// apart, however carefully it was chosen.
///
/// So: `x -> E·x / (1 + E·x)` in linear light, which is the shape of the curve,
/// with `E` measured off a screenshot of a lit floor rather than guessed --
/// 4.8, fitted across two materials in the proving ground. It is not the
/// renderer's exact curve and does not need to be; it has the knee in the right
/// place, which is the thing a palette has to be judged against.
pub fn lit(albedo: [f32; 3]) -> [f32; 3] {
    const E: f32 = 4.8;
    let a = tint::linear(albedo);
    tint::srgb([
        E * a[0] / (1.0 + E * a[0]),
        E * a[1] / (1.0 + E * a[1]),
        E * a[2] / (1.0 + E * a[2]),
    ])
}

/// What a material is made of, as a swatch from the borrowed palette.
///
/// One line each, and each line is a decision somebody can disagree with in a
/// word: *rock should be warmer than that*, *sand is too yellow*. That is the
/// point of naming a family and a shade rather than writing three floats --
/// three floats are not a decision anybody can review.
///
/// **The shades sit lower than they look like they should**, mostly 500 to 800.
/// A swatch card is unlit and a game is not: the sun and the tonemap carry a
/// surface a long way up from its albedo (see [`lit`]), by roughly two shades.
/// Picked at the value they are wanted on screen, a set of 300s and 400s comes
/// out as a wash of pastels with no weight anywhere -- which is what happened,
/// and is why this paragraph exists. Snow is the pale exception and is meant
/// to be.
///
/// What each one is doing:
///
/// - **Ground** is bare packed earth and the single largest area in most
///   arenas, so it is the one worth getting right. It is `amber` deep enough
///   to be soil rather than gold -- a sunlit warm earth with real colour in it.
///   The obvious choice was a family actually called *brown*, and measuring it
///   is what ruled it out: every UI palette's brown is deliberately muted, at
///   about a fifth of the colour of its oranges, because a brown in an
///   interface is a background. Laid over a whole floor it is a car park.
/// - **Rock** is cool where the ground is warm, which is what makes a boulder
///   read as a different substance from the dirt it is sitting on.
/// - **Stone** is worked stone -- walls, platforms, the things somebody built.
///   Cooler and bluer again, because separating built from found at a glance
///   is a thing a player does while moving.
/// - **Grass** is `green` rather than `lime` or `emerald`: lime is a spring
///   yellow-green that goes acid under a warm sun, emerald is nearly teal.
/// - **Sand** is `amber` light enough to read as sun-bleached.
/// - **Peat** is the darkest thing here, and the one place a muted brown is
///   right: wet ground has had the colour soaked out of it.
/// - **Water** is `cyan`, not `sky`: a lake is greener than the air above it.
/// - **Wood** is `orange` deep, which is redder than the ground it is lying on
///   -- timber against dirt, and far enough round the wheel to tell apart.
/// - **Ash** is a cool dark grey, and **snow** the one swatch above the band.
/// - **Crystal** (the Deep's Caverns) is `violet` and light: the one thing in
///   a cave that should catch the eye, and a hue nothing else here has.
pub fn local(material: Material) -> [f32; 3] {
    use crate::swatch::{self, S200, S300, S500, S600, S700, S800};
    match material {
        Material::Ground => swatch::AMBER.at(S700),
        Material::Rock => swatch::BLUE_GREY.at(S600),
        Material::Stone => swatch::SLATE.at(S500),
        Material::Ash => swatch::SLATE.at(S700),
        Material::Grass => swatch::GREEN.at(S700),
        Material::Sand => swatch::AMBER.at(S500),
        Material::Peat => swatch::BROWN.at(S800),
        Material::Wood => swatch::ORANGE.at(S800),
        Material::Water => swatch::CYAN.at(S600),
        Material::Snow => swatch::SLATE.at(S300),
        Material::Crystal => swatch::VIOLET.at(S200),
    }
}

/// How far down a side of broken ground ([`Palette::cut_earth`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    Topsoil,
    Earth,
    Stone,
}

/// Every material, for anything that wants to walk them.
pub const EVERY: [Material; 11] = [
    Material::Ground,
    Material::Rock,
    Material::Stone,
    Material::Ash,
    Material::Grass,
    Material::Sand,
    Material::Peat,
    Material::Wood,
    Material::Water,
    Material::Snow,
    Material::Crystal,
];
/// The palette for an arena. Derived from its sky, so an arena that has one has
/// both.
pub fn of(id: ArenaId) -> Palette {
    let palette = Palette::under(&crate::skies::of(id));
    match id {
        // The bowl's shade, for the camp that stands under the bowl's day.
        ArenaId::YARD => Palette {
            shade: crate::skies::BOWL_SHADE,
            ..palette
        },
        _ => palette,
    }
}
impl Palette {
    /// **A way on**, drawn as a light where a seam of the valley is: the
    /// arena's own pastel when the way is open, and a cold grey of the same
    /// lightness when a dark waystone holds it. Derived, so a new place has
    /// its beacons without anybody choosing them.
    pub fn beacon(&self, lit: bool) -> [f32; 3] {
        if lit {
            self.sheen
        } else {
            let l = Lch::of(self.sheen);
            Lch {
                l: l.l * 0.8,
                c: 0.01,
                h: Lch::of(self.shade).h,
            }
            .rgb()
        }
    }

    /// **The face of a cliff** whose top is `top`: rock under a soft top --
    /// turf, snow, sand on a terrace is a skin on stone -- and the top's own
    /// stuff a step darker on bare rock or on something `thin`, a hedge, which
    /// is what it is all the way down.
    pub fn cliff_face(&self, top: Material, thin: bool) -> [f32; 3] {
        if top == Material::Rock || thin {
            let c = Lch::of(self.of(top));
            Lch { l: c.l * 0.88, ..c }.rgb()
        } else {
            self.of(Material::Rock)
        }
    }

    /// An updraft: the light itself, which is all rising air is.
    pub fn draft(&self) -> [f32; 3] {
        self.surface([0.94, 0.96, 1.0])
    }
    /// **The land's colour** at a point (`sim::valley::land`): what its
    /// ground is made of, turned to bare rock as it steepens past
    /// `steepest` (slope as rise over run), and laid with old snow high up a
    /// mountainside -- `rise` metres over the floor it rises from, snow
    /// starting at forty and whole by sixty. A mountain reads as a mountain
    /// because its faces are rock and its tops are white; nobody had to paint
    /// either.
    pub fn land(&self, ground: Material, slope: f32, steepest: f32, rise: f32) -> [f32; 3] {
        let base = self.of(ground);
        let rock = self.cliff_face(Material::Rock, false);
        let bare = ((slope - steepest * 0.7) / (steepest * 0.6)).clamp(0.0, 1.0);
        let c = tint::mix(base, rock, bare * bare * (3.0 - 2.0 * bare));
        let snow = ((rise - 40.0) / 20.0).clamp(0.0, 1.0);
        // Snow lies thinner on what is steeper.
        let lies = snow * (1.0 - 0.6 * bare);
        tint::mix(c, self.of(Material::Snow), lies)
    }

    /// **The side of a plate of broken ground** (`sim::heave`), by how far
    /// down it is: dark topsoil with its roots, the brown earth under it,
    /// and stone low down.
    pub fn cut_earth(&self, down: Cut) -> [f32; 3] {
        match down {
            Cut::Topsoil => self.surface([0.42, 0.30, 0.20]),
            Cut::Earth => self.surface([0.66, 0.48, 0.32]),
            Cut::Stone => tint::mix(
                self.surface([0.60, 0.54, 0.47]),
                self.of(Material::Rock),
                0.35,
            ),
        }
    }

    /// **A tree's leaves**: the place's grass, deeper and darker for a pine,
    /// a step lighter and warmer for a broadleaf -- so a wood is the same
    /// green as the meadow it stands in, and a pine wood reads darker than a
    /// copse from across the valley.
    pub fn foliage(&self, pine: bool) -> [f32; 3] {
        let g = Lch::of(self.of(Material::Grass));
        if pine {
            Lch {
                l: g.l * 0.62,
                c: g.c * 1.1,
                h: g.h + 0.02,
            }
            .rgb()
        } else {
            Lch {
                l: g.l * 0.85,
                c: g.c * 1.2,
                h: g.h - 0.03,
            }
            .rgb()
        }
    }

    /// **A trodden road**: earth, the same brown everywhere, balanced into
    /// this palette the way a prop's colour is ([`Palette::surface`]). A
    /// road read as earth under every sky; the ground's own colour turned it
    /// purple under a lilac one.
    pub fn trodden(&self) -> [f32; 3] {
        self.surface([0.58, 0.47, 0.36])
    }

    /// **A grown giant's bark** (`sim::valley::trees`), by its kind: a
    /// Sentinel's the red-brown of a redwood's, an Elder's the grey-brown of
    /// an old oak's, a Strangler's the pale grey of a fig's -- each a step
    /// lighter than a sapling's, because a trunk twenty metres across is
    /// seen mostly from its shaded side.
    pub fn grown_bark(&self, kind: sim::valley::trees::Kind) -> [f32; 3] {
        use sim::valley::trees::Kind;
        let wood = self.of(Material::Wood);
        match kind {
            Kind::Sentinel => tint::mix(wood, [0.70, 0.46, 0.34], 0.6),
            Kind::Elder => tint::mix(wood, [0.74, 0.68, 0.60], 0.55),
            Kind::Strangler => tint::mix(wood, [0.82, 0.80, 0.74], 0.65),
        }
    }

    /// **Footing on a grown giant**: the top of a limb you can stand on,
    /// worn pale and mossed where feet go -- what tells a limb that bears you
    /// from one that does not, which stays bark.
    pub fn grown_footing(&self, kind: sim::valley::trees::Kind) -> [f32; 3] {
        let bark = self.grown_bark(kind);
        let moss = Lch::of(tint::mix(bark, self.moss(), 0.5));
        Lch {
            l: (moss.l * 1.15).min(0.78),
            ..moss
        }
        .rgb()
    }

    /// **A shelf fungus**: the cream of a bracket's top, the same on every
    /// tree, balanced into the place's light.
    pub fn shelf(&self) -> [f32; 3] {
        self.surface([0.86, 0.74, 0.52])
    }

    /// **A canopy's top**: the leaves where they are a floor, a step lighter
    /// and yellower than the crown's own -- a meadow in the air.
    pub fn canopy(&self, kind: sim::valley::trees::Kind) -> [f32; 3] {
        let g = Lch::of(self.grown_leaves(kind));
        Lch {
            l: (g.l * 1.3).min(0.9),
            h: g.h + 0.03,
            ..g
        }
        .rgb()
    }

    /// **A grown giant's leaves**: a Sentinel's needles the pine's, an
    /// Elder's the broadleaf's, a Strangler's a glossier, yellower green.
    pub fn grown_leaves(&self, kind: sim::valley::trees::Kind) -> [f32; 3] {
        use sim::valley::trees::Kind;
        match kind {
            Kind::Sentinel => self.foliage(true),
            Kind::Elder => self.foliage(false),
            Kind::Strangler => {
                let g = Lch::of(self.foliage(false));
                Lch {
                    l: g.l * 1.05,
                    h: g.h + 0.04,
                    ..g
                }
                .rgb()
            }
        }
    }

    /// A tree's trunk: the place's timber, darker and greyer -- bark is
    /// weathered wood, and a red trunk reads as a painted post.
    pub fn bark(&self) -> [f32; 3] {
        let w = Lch::of(self.of(Material::Wood));
        Lch {
            l: w.l * 0.62,
            c: w.c * 0.55,
            ..w
        }
        .rgb()
    }

    /// **A crag**: a pillar of bare rock standing on its own, a step lighter
    /// than the rock of a cliff -- it stands out in the light on every side,
    /// where a cliff's face is in its own shadow, and drawn as dark as a
    /// cliff it read as a monolith.
    pub fn crag(&self) -> [f32; 3] {
        let r = Lch::of(self.of(Material::Rock));
        Lch {
            l: (r.l * 1.22).min(0.85),
            ..r
        }
        .rgb()
    }

    /// **A stem of the Underfall's lid**: a pillar of rock a hundred metres
    /// tall, seen across a kilometre of air. The crag's colour warmed with
    /// the soil's and a step darker, so that through the haze it stands as
    /// rock against the pale underside it runs into, not as grey against
    /// grey (docs/world/lip/built/r4_*.png: "flat grey stumps").
    pub fn stem_rock(&self) -> [f32; 3] {
        let c = Lch::of(tint::mix(self.crag(), self.soil(), 0.6));
        Lch {
            l: c.l * 0.95,
            c: c.c * 2.4,
            ..c
        }
        .rgb()
        .map(|v| v.clamp(0.0, 1.0))
    }

    /// **The leaves of a tree on the lid's rim**, which are green. The
    /// meadow's own green is cool (toward teal), and seen through the haze
    /// a crown of it was a blue-teal mushroom; a leaf is yellower than
    /// grass is.
    pub fn rim_leaf(&self, conifer: bool) -> [f32; 3] {
        let g = Lch::of(self.of(Material::Grass));
        let l = if conifer {
            Lch {
                l: g.l * 0.7,
                c: g.c * 1.25,
                h: g.h - 0.075,
            }
        } else {
            Lch {
                l: g.l * 1.05,
                c: g.c * 1.6,
                h: g.h - 0.115,
            }
        };
        l.rgb().map(|v| v.clamp(0.0, 1.0))
    }

    /// **Mortar**, between dressed stones: the stone, a good step darker and
    /// greyer -- a joint is a shadow with a little lime in it.
    pub fn mortar(&self) -> [f32; 3] {
        let s = Lch::of(self.of(Material::Stone));
        Lch {
            l: s.l * 0.62,
            c: s.c * 0.5,
            ..s
        }
        .rgb()
    }

    /// **Basalt** (`sim::arena::waterfall`): the place's rock, darker, greyer
    /// and a touch cold -- old lava, which is near black wet and slate grey
    /// dry, and reads as a different stone from the cliffs round it.
    pub fn basalt(&self) -> [f32; 3] {
        let r = Lch::of(self.of(Material::Rock));
        Lch {
            l: r.l * 0.7,
            c: r.c * 0.45,
            h: 0.66,
        }
        .rgb()
    }

    /// **The top of a basalt column**: worn paler than its sides where
    /// nothing grows, and wearing what the box's top is made of where
    /// something does -- moss on a ledge, snow on a cairn.
    pub fn basalt_top(&self, top: Material) -> [f32; 3] {
        let worn = {
            let b = Lch::of(self.basalt());
            Lch {
                l: (b.l * 1.35).min(0.8),
                ..b
            }
            .rgb()
        };
        match top {
            // Moss in patches on worn stone, not a lawn.
            Material::Grass => tint::mix(worn, self.moss(), 0.45),
            Material::Snow => self.of(Material::Snow),
            _ => worn,
        }
    }

    /// **Falling water**: the place's water, paler and whiter -- a fall is
    /// mostly air and foam, and reads lighter than the pool it lands in.
    pub fn falling_water(&self) -> [f32; 3] {
        tint::mix(self.of(Material::Water), [0.94, 0.97, 1.0], 0.55)
    }

    /// **Dust off a wall** a fighter is sliding down or kicking off
    /// (2026-10-20): the face's own colour ground to powder -- paler and
    /// greyer than the thing it was scraped off, because powder scatters the
    /// light it is lit by -- and pulled a little further toward the light, so
    /// it reads as that wall's dust under every sky without anybody choosing
    /// one. Pale enough to show against the face it comes off.
    pub fn dust(&self, face: Material) -> [f32; 3] {
        let c = Lch::of(self.of(face));
        let pale = Lch {
            l: (c.l * 1.2 + 0.14).min(0.93),
            c: c.c * 0.5,
            h: c.h,
        }
        .rgb();
        tint::mix(pale, self.light, 0.2)
    }

    /// **The Shelf's underside** (`sim::underfall`): land seen from below --
    /// the place's rock turned to earth, shadowed and cold, because nothing
    /// under it is lit by anything but the basin's bounce. Much darker than
    /// anything lit around it, so that it reads as nearer and overhead, a
    /// ceiling, where a cliff face would be pale.
    pub fn overhang(&self) -> [f32; 3] {
        let r = Lch::of(tint::mix(self.of(Material::Rock), self.soil(), 0.45));
        let dark = Lch {
            l: r.l * 0.45,
            c: r.c * 0.8,
            ..r
        }
        .rgb();
        tint::mix(dark, [0.1, 0.14, 0.3], 0.5)
    }

    /// **A land's lit rim** (the Shelf's edge): turf and soil with the low
    /// sun on them, warm against the cold underside -- the one bright line
    /// that tells a lid of rock from a ceiling. Never above 1.
    pub fn lit_rim(&self) -> [f32; 3] {
        let c = tint::mix(
            tint::mix(self.of(Material::Grass), self.light, 0.5),
            [1.0, 0.93, 0.72],
            0.45,
        );
        c.map(|v| (v * 1.2).clamp(0.0, 1.0))
    }

    /// **Water the sun reaches through a rent in the Shelf**: the lake's own
    /// colour lifted and turned warm, as a pool is where a window of light
    /// lies on it. Never above 1.
    pub fn lit_water(&self) -> [f32; 3] {
        let c = tint::mix(self.of(Material::Water), [1.0, 0.9, 0.6], 0.8);
        c.map(|v| (v * 1.1).clamp(0.0, 1.0))
    }

    /// **Haze lit by that sun**, the air in a shaft: pale and warm, the
    /// colour a faint, see-through shaft is drawn in. Never above 1.
    pub fn shaft(&self) -> [f32; 3] {
        let c = tint::mix(self.mist(), [1.0, 0.93, 0.72], 0.55);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// **The Shelf's underside**: earth that the lit basin lights from
    /// below -- warm and light at an open edge (`k` 1), darker and colder
    /// deep in under the lid (`k` 0), never black. `game::forms` gives its
    /// faces the normal that takes the key light, because bounce off the
    /// meadow is what this stands for.
    pub fn rent_bounce(&self, k: f32) -> [f32; 3] {
        // Bounce is a thing of the open edge: it falls off with the cube of
        // how near the rent or the Lip's face is, so what is deep in under
        // the lid is rock and root in shadow -- cool, dark, and not turf.
        //
        // **Not darker than the renderer can show.** An albedo under a few
        // hundredths is lost beside the ambient's own reflection, which is
        // the arena's green; it came out as turf (docs/world/lip/built/r3_*).
        // So the shadow here is a slate with some earth in it, dark but
        // above that floor.
        let k = k.clamp(0.0, 1.0);
        let edge = k * k * k;
        let shadow = tint::mix([0.20, 0.22, 0.27], self.soil().map(|v| v * 0.5), 0.2);
        // What the lit basin throws up is the warm of sunlit sand and earth,
        // not of the water or the grass (which came out green).
        let warm = tint::mix([0.78, 0.58, 0.40], self.soil(), 0.3);
        tint::mix(shadow, warm, 0.6 * edge).map(|v| v.clamp(0.0, 1.0))
    }

    /// **Haze**: a colour taken `amount` of the way to the sky's horizon
    /// (`look::lightwell::haze`), as far things are. Never above 1.
    pub fn hazed(&self, rgb: [f32; 3], horizon: [f32; 3], amount: f32) -> [f32; 3] {
        tint::mix(rgb, horizon, amount.clamp(0.0, 1.0)).map(|v| v.clamp(0.0, 1.0))
    }

    /// **A cloud** in the sky seen through the rent: white, with the horizon
    /// in it. Never above 1.
    pub fn cloud(&self, horizon: [f32; 3]) -> [f32; 3] {
        tint::mix([1.0, 1.0, 1.0], horizon, 0.18).map(|v| v.clamp(0.0, 1.0))
    }

    /// **The face of a rent**, soil at the top (`depth` 0) down to the rock
    /// the lid is made of (1): a cut in land, which is earth first.
    pub fn rent_strata(&self, depth: f32) -> [f32; 3] {
        let c = tint::mix(self.soil(), self.of(Material::Rock), depth.clamp(0.0, 1.0));
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// **The turf over a rent's edge**: the place's grass, with the sun on
    /// it. Green, where the lit rim of the Shelf from afar is the warmth of
    /// it.
    pub fn rent_turf(&self) -> [f32; 3] {
        let c = tint::mix(self.of(Material::Grass), self.lit_rim(), 0.3);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// **Roots, and the trunks over a rent**: soil darkened and greyed, the
    /// colour of what has grown out of it.
    pub fn rent_bark(&self) -> [f32; 3] {
        let s = Lch::of(self.soil());
        Lch {
            l: s.l * 0.95,
            c: s.c * 0.7,
            ..s
        }
        .rgb()
    }

    /// **A bird against the sky**, seen from far below: a dark slate, cool,
    /// a little paler for being far (`haze`, 0..1, toward `horizon`). Never
    /// above 1.
    pub fn bird(&self, horizon: [f32; 3], haze: f32) -> [f32; 3] {
        let slate = tint::mix(self.overhang(), [0.16, 0.2, 0.3], 0.6);
        tint::mix(slate, horizon, haze.clamp(0.0, 1.0)).map(|v| v.clamp(0.0, 1.0))
    }

    /// **A rope of water** let down from the lid's underside: foam with the
    /// sky's light in it, pale against the dark ceiling. Never above 1.
    pub fn drip(&self) -> [f32; 3] {
        tint::mix(self.foam(), self.light, 0.25).map(|v| v.clamp(0.0, 1.0))
    }

    /// **A long vine** hanging from the lid: the canopy's green, darkened.
    /// Never above 1.
    pub fn vine(&self) -> [f32; 3] {
        let c = tint::mix(
            self.canopy(sim::valley::trees::Kind::Elder),
            self.soil(),
            0.35,
        );
        c.map(|v| (v * 0.85).clamp(0.0, 1.0))
    }

    /// **A sign of the herd on the ground** (`sim::underfall::signs`): a
    /// print is the mud darkened, a feather the foam, a patch of trodden
    /// ground the soil lightened. Never above 1.
    pub fn sign(&self, kind: sim::underfall::signs::Kind) -> [f32; 3] {
        use sim::underfall::signs::Kind;
        let c = match kind {
            Kind::Print => tint::mix(self.soil(), [0.1, 0.09, 0.08], 0.5),
            Kind::Feather => tint::mix(self.foam(), [1.0, 1.0, 1.0], 0.5),
            Kind::Patch => tint::mix(self.soil(), self.foam(), 0.45),
        };
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// **What the herd and its hunter left on the dry bank**, one named colour
    /// each (`game::forms::trail`). All are the bank's own earth and the
    /// water's foam, mixed -- nothing is a second palette -- and all are held
    /// well off the turf's lightness and hue: the bank lies in the Lip's
    /// shade, lit by cold sky, which takes a mid brown to a slate no darker
    /// than the grass round it. A mark there reads by being **light and warm**
    /// (ochre, straw, bone), the only warm things on a cold ground
    /// (`docs/world/creatures/signs-reel/`).
    ///
    /// Trodden earth: bare soil where the turf is scuffed away. Never above 1.
    pub fn bank_trodden(&self) -> [f32; 3] {
        let c = tint::mix(self.trodden(), [0.97, 0.80, 0.52], 0.62);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// The hollow of a print: wet mud, the darkest thing on the bank and
    /// still brown, not black.
    pub fn bank_hollow(&self) -> [f32; 3] {
        let c = tint::mix(self.soil(), [0.34, 0.20, 0.10], 0.6);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// The heave of mud round a print: crumbling, drier, lighter than the
    /// earth round it, so it catches the light the hollow does not.
    pub fn bank_heave(&self) -> [f32; 3] {
        let c = tint::mix(self.trodden(), [1.0, 0.90, 0.66], 0.72);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// Turf that was lain on and has dried: pale straw, the colour a
    /// flattened patch shows against the green round it.
    pub fn bank_flattened(&self) -> [f32; 3] {
        let c = tint::mix(self.trodden(), [0.98, 0.92, 0.60], 0.7);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// A down feather: a dull off-white, grey and warm, not the water's foam
    /// and nowhere near white (lit it was the brightest thing on the bank,
    /// 2026-12-09). Never above 1.
    pub fn down(&self) -> [f32; 3] {
        let c = tint::mix(self.foam(), [0.78, 0.76, 0.70], 0.8);
        c.map(|v| (v * 0.6).clamp(0.0, 1.0))
    }

    /// Bone, long bleached: sand taken most of the way to white.
    pub fn bone(&self) -> [f32; 3] {
        let c = tint::mix(self.of(Material::Sand), [1.0, 0.95, 0.80], 0.72);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// Where bone met the ground: stained to the soil.
    pub fn bone_stain(&self) -> [f32; 3] {
        let c = tint::mix(self.bone(), [0.62, 0.46, 0.28], 0.5);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// The turf worn toward bare soil, `wear` in 0..1 of the way: the one
    /// colour a trodden band takes from its margin (0, the turf itself) to
    /// its middle.
    pub fn bank_worn(&self, wear: f32) -> [f32; 3] {
        let c = tint::mix(
            self.of(Material::Grass),
            self.bank_trodden(),
            wear.clamp(0.0, 1.0),
        );
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// The floor of a drag furrow: wet mud, a little lifted toward the
    /// earth round it so it is not the print's black.
    pub fn bank_furrow(&self) -> [f32; 3] {
        let c = tint::mix(self.bank_hollow(), self.bank_trodden(), 0.25);
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// Bone from its stained foot (`t` 0) to its bleached length (`t` 1).
    pub fn bone_between(&self, t: f32) -> [f32; 3] {
        let c = tint::mix(self.bone_stain(), self.bone(), t.clamp(0.0, 1.0));
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// **Mist at the foot of a fall**: foam, with the air's colour in it.
    pub fn mist(&self) -> [f32; 3] {
        tint::mix(self.foam(), self.light, 0.35)
    }

    /// **One puff of that mist**, `t` in 0..1 from its shaded to its
    /// sunlit side: mist is lit from every side, so it runs up to white.
    pub fn mist_puff(&self, t: f32) -> [f32; 3] {
        let c = tint::mix(self.mist(), [1.0, 1.0, 1.0], 0.5 * t.clamp(0.0, 1.0));
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// **A falling river's shades**, `t` in 0..1: the dark water between the
    /// ropes at 0, the white of a rope at 1.
    pub fn fall_shade(&self, t: f32) -> [f32; 3] {
        let deep = tint::mix(self.of(Material::Water), [0.14, 0.22, 0.36], 0.4);
        let c = tint::mix(deep, self.foam(), t.clamp(0.0, 1.0));
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// **Foam where a fall lands**: a fall's shade pulled toward foam as
    /// `foot` goes 0..1.
    pub fn fall_foot(&self, shade: [f32; 3], foot: f32) -> [f32; 3] {
        let c = tint::mix(shade, self.foam(), foot.clamp(0.0, 1.0));
        c.map(|v| v.clamp(0.0, 1.0))
    }

    /// **Foam and spray**, where a fall lands: nearly white.
    pub fn foam(&self) -> [f32; 3] {
        tint::mix(self.of(Material::Water), [0.97, 0.98, 1.0], 0.85)
    }

    /// **Spray thrown up by something going into water**: the foam, held a
    /// little toward the water so it is not a white cut-out in a dim place.
    pub fn splash_spray(&self) -> [f32; 3] {
        let c = tint::mix(self.of(Material::Water), SPLASH_PALE, 0.94);
        c.map(|v| v.clamp(0.0, SPLASH_MOST))
    }

    /// **The ring it leaves lying on the surface**: the same, further toward
    /// the water.
    pub fn splash_ring(&self) -> [f32; 3] {
        let c = tint::mix(self.of(Material::Water), SPLASH_PALE, 0.82);
        c.map(|v| v.clamp(0.0, SPLASH_MOST))
    }

    /// **The turf on the Underfall's Lip**: the rim of the basin seen from
    /// above, in the light the place has -- olive and a little yellow, a
    /// step lighter than the meadow's own dark green (`of(Grass)` drew the
    /// Lip as one flat dark slab, docs/world/lip/built/air_first.png). Never
    /// above 1.
    pub fn lip_turf(&self) -> [f32; 3] {
        self.surface([0.55, 0.72, 0.30]).map(|v| v.clamp(0.0, 1.0))
    }

    /// **The weathered rock of the Lip**: pale and warm, the rim rock where
    /// the turf has worn through, lighter than the crag so a top that is
    /// mostly turf still has bone in it. Never above 1.
    pub fn lip_rock(&self) -> [f32; 3] {
        tint::mix(self.surface([0.95, 0.90, 0.76]), [1.0, 0.93, 0.76], 0.6)
            .map(|v| v.clamp(0.0, 1.0))
    }

    /// **The dry earth of the Lip**: where the turf is thin and in the
    /// cracks, the trodden road's brown a step warmer. Never above 1.
    pub fn lip_soil(&self) -> [f32; 3] {
        self.surface([0.85, 0.58, 0.36]).map(|v| v.clamp(0.0, 1.0))
    }

    /// **Moss**, on the tops of old stone and the north of a trunk: the
    /// place's grass, darker and a touch yellower.
    pub fn moss(&self) -> [f32; 3] {
        let g = Lch::of(self.of(Material::Grass));
        Lch {
            l: g.l * 0.78,
            c: g.c * 1.05,
            h: g.h + 0.02,
        }
        .rgb()
    }

    /// **Soil**, where turf is cut -- the lip of a floating island, a bank's
    /// face: the trodden road's earth, a shade darker.
    pub fn soil(&self) -> [f32; 3] {
        let t = Lch::of(self.trodden());
        Lch { l: t.l * 0.72, ..t }.rgb()
    }

    /// **A roof**: fired tile, warm, balanced into the palette like a prop.
    /// Every house in a town wears the same family of reds, so a roof line
    /// reads as a town from across a valley.
    pub fn roof(&self) -> [f32; 3] {
        self.surface([0.62, 0.30, 0.22])
    }

    /// **Plaster**, a house's walls between its timbers: warm off-white.
    pub fn plaster(&self) -> [f32; 3] {
        self.surface([0.86, 0.80, 0.68])
    }

    /// **A house's framing**: the place's timber, dark, so the frame reads
    /// against the plaster.
    pub fn framing(&self) -> [f32; 3] {
        let w = Lch::of(self.of(Material::Wood));
        Lch { l: w.l * 0.55, ..w }.rgb()
    }

    /// **Cloth**, a banner or an awning: the place's accent at full voice.
    pub fn cloth(&self) -> [f32; 3] {
        let a = Lch::of(self.sheen);
        Lch {
            l: (a.l * 0.8).min(0.7),
            c: (a.c * 1.6).max(0.12),
            ..a
        }
        .rgb()
    }

    /// **Flowers** in a meadow: small and few, the warm complement of the
    /// grass, so a patch of them is a point of colour rather than a stain.
    pub fn bloom(&self, k: u32) -> [f32; 3] {
        match k % 3 {
            0 => self.surface([0.92, 0.82, 0.35]),
            1 => self.surface([0.88, 0.50, 0.62]),
            _ => self.surface([0.95, 0.94, 0.90]),
        }
    }
}

/// **A far ridge**, for the lookout's view of the valley: the ground's
/// colour fading into the horizon's with distance, `t` from near (0) to far
/// (1) -- aerial perspective, as one mix.
pub fn far_ridge(horizon: [f32; 3], ground: [f32; 3], t: f32) -> [f32; 3] {
    tint::mix(ground, horizon, 0.35 + 0.6 * t.clamp(0.0, 1.0))
}

/// How much lighter or darker the floor is for standing `height` metres above
/// or below its plain: the relief's shading, as a factor on the floor's colour.
///
/// The floor's rises and dips (`sim::arena::relief`) are a few tens of
/// centimetres over several metres, which tilts the ground a handful of
/// degrees; under a sun sixty degrees up, that is a change in lighting of a
/// few percent, and a hill that is only a few percent is a hill nobody sees.
/// What makes a swell read on real ground is not the sun but the sky: a
/// crown sees the whole dome and a hollow sees less of it, and dust, water
/// and growth all collect downhill, so a dip is darker than the plain for
/// three reasons at once. This is that, as one number per metre: a sixth
/// lighter at half a metre up and a sixth darker at half a metre down,
/// clamped so a tall rise never bleaches.
///
/// Multiplied into the vertex colour, so it goes through `lit` with
/// everything else and is judged on the sheet the same way.
pub fn relief_shade(height: f32) -> f32 {
    (1.0 + 0.33 * height).clamp(0.72, 1.28)
}

#[cfg(test)]
mod tests {
    /// The light a rock in the shade is lent: a face (which only the ambient
    /// reaches) more than a top, never less than none, and the shade's blue
    /// partly taken out.
    #[test]
    fn the_bounce_is_a_lift_that_warms() {
        let p = of(ArenaId::UNDERFALL);
        let (face, top) = (p.bounce(0.0), p.bounce(1.0));
        for b in [face, top] {
            assert!(b.gain.is_finite() && b.gain > 1.0, "{b:?}");
            assert!(b.tint.iter().all(|t| *t > 0.0 && *t <= 1.0), "{b:?}");
        }
        assert!(face.gain > top.gain, "face {face:?} top {top:?}");
        // The shade is blue, so red keeps the most and blue the least.
        assert!(
            face.tint[0] > face.tint[1] && face.tint[1] > face.tint[2],
            "{face:?}"
        );
    }

    use super::*;

    #[test]
    fn a_fall_is_shaded_down_its_height_in_the_underfall_and_nowhere_else() {
        let c = [0.8, 0.85, 0.9];
        for arena in sim::arena::all() {
            let p = of(arena.id);
            let (foot, top) = (p.down_the_height(c, 0.0), p.down_the_height(c, 1.0));
            assert_eq!(top, c, "{}", arena.name);
            if arena.id == ArenaId::UNDERFALL {
                assert!(foot[0] < top[0] * 0.7, "the foot is darker");
                assert!(foot.iter().all(|v| (0.0..=1.0).contains(v)));
            } else {
                assert_eq!(foot, c, "{}: a flat fall", arena.name);
            }
        }
    }

    const EVERY: [Material; 10] = [
        Material::Ground,
        Material::Stone,
        Material::Grass,
        Material::Rock,
        Material::Sand,
        Material::Snow,
        Material::Ash,
        Material::Peat,
        Material::Water,
        Material::Wood,
    ];

    #[test]
    fn nothing_anywhere_comes_out_as_mud_or_as_neon() {
        // The two failures a generated palette has: a surface so dark it reads
        // as a hole, and one so loud it fights the accent. Checked across every
        // arena, because the derivation is what will colour the next one.
        for arena in sim::arena::all() {
            let p = of(arena.id);
            for m in EVERY {
                let c = Lch::of(p.of(m));
                let (name, m) = (arena.name, format!("{m:?}"));
                assert!(c.l >= BAND.0 - 0.01, "{name}/{m}: dark ({:.2})", c.l);
                assert!(c.l <= BAND.1 + 0.01, "{name}/{m}: blown out ({:.2})", c.l);
                assert!(c.c <= CHROMA.1 + 0.005, "{name}/{m}: neon ({:.3})", c.c);
            }
        }
    }

    #[test]
    fn wall_dust_shows_against_the_wall_it_comes_off() {
        // A slide's dust is what says the hand is dragging on the face
        // (2026-10-20); dust the colour of the face is invisible on it.
        for arena in sim::arena::all() {
            let p = of(arena.id);
            for m in EVERY {
                let (face, dust) = (Lch::of(p.of(m)), Lch::of(p.dust(m)));
                // Snow is as pale as powder already: its spray is white on
                // white, and shows by its shading as it leaves the face.
                let lighter = if face.l > 0.8 { -0.02 } else { 0.04 };
                assert!(
                    dust.l > face.l + lighter,
                    "{}/{m:?}: dust {:.2} on a face {:.2}",
                    arena.name,
                    dust.l,
                    face.l
                );
            }
        }
    }

    #[test]
    fn a_player_can_still_tell_the_floor_apart() {
        // Unification is a hue rotation toward one hue, so enough of it turns
        // ten materials into one. This is the line past which the trick costs
        // the game something: a fighter reads what they are standing on at a
        // glance and must not have to look twice.
        for arena in sim::arena::all() {
            let p = of(arena.id);
            for (i, a) in EVERY.iter().enumerate() {
                for b in &EVERY[i + 1..] {
                    let (x, y) = (Lch::of(p.of(*a)), Lch::of(p.of(*b)));
                    let turn = (x.h - y.h).abs().min(1.0 - (x.h - y.h).abs());
                    let apart = (x.l - y.l).abs() + (x.c - y.c).abs() * 2.0 + turn;
                    assert!(
                        apart > 0.035,
                        "{}: {a:?} and {b:?} have become the same surface",
                        arena.name
                    );
                }
            }
        }
    }

    #[test]
    fn the_accent_is_never_just_more_of_the_light() {
        // What makes an accent read as a decision is that it is nowhere near
        // the light. If the derivation ever lands it next door, every edge in
        // the arena goes quietly beige and the whole technique is invisible.
        for arena in sim::arena::all() {
            let p = of(arena.id);
            let (a, l) = (Lch::of(p.accent), Lch::of(p.light));
            let apart = (a.h - l.h).abs();
            let turn = apart.min(1.0 - apart);
            assert!(
                turn > 0.3,
                "{}: the accent is {turn:.2} of a turn from the light",
                arena.name
            );
            // Louder than the arena *typically* is, rather than louder than
            // everything in it. Insisting it beat the most saturated surface
            // meant a quiet accent hue dragged the whole palette down to stay
            // under it; what an accent actually needs is to be a different
            // colour, somewhere nothing else is.
            let usual: f32 =
                EVERY.iter().map(|m| Lch::of(p.of(*m)).c).sum::<f32>() / EVERY.len() as f32;
            assert!(
                a.c > usual,
                "{}: the accent ({:.3}) is duller than an average surface ({usual:.3})",
                arena.name,
                a.c
            );
        }
    }

    #[test]
    fn the_pastel_is_pale_and_the_accent_is_not() {
        // The two jobs, and the reason there are two colours. A highlight is
        // light and soft; a mark meant to be noticed is neither. Run the
        // saturated one along every edge in the arena and it stops being an
        // accent and becomes a second base colour fighting the first.
        for arena in sim::arena::all() {
            let p = of(arena.id);
            let (sheen, accent) = (Lch::of(p.sheen), Lch::of(p.accent));
            let name = arena.name;
            assert!(
                sheen.l > BAND.1,
                "{name}: the pastel is not lighter than a surface"
            );
            // Measured across the whole wheel the worst case is 0.43, in the
            // yellows, where even a pale shade keeps a lot of colour because a
            // desaturated yellow stops looking like yellow at all.
            assert!(
                sheen.c < accent.c * 0.45,
                "{name}: the pastel is not soft ({:.3} against {:.3})",
                sheen.c,
                accent.c
            );
            // Loose on purpose. A hand-tuned ramp **drifts in hue** from its
            // light end to its dark one -- a designer warms the pale shades and
            // cools the deep ones so neither looks washed out, and across these
            // the drift reaches a thirteenth of a turn. That is a property of a
            // palette somebody balanced, not an error: the two still read as
            // the same colour, which is all this is checking. The old limit
            // here was written when both were computed from one angle, and
            // arithmetic has no reason to drift.
            let turn = (sheen.h - accent.h).abs();
            assert!(
                turn.min(1.0 - turn) < 0.09,
                "{name}: the pastel and the accent are not the same colour"
            );
        }
    }

    #[test]
    fn a_shadow_is_filled_with_sky_and_not_with_darkness() {
        // What makes a shadow look like an afternoon rather than like a hole.
        // It has to be a *colour*, and it has to be a different one from the
        // light, or every shadow in the game is just the base colour turned
        // down.
        for arena in sim::arena::all() {
            // The cave has no sky to fill anything, and the lab's sky is flat
            // on purpose -- it is where jumps are measured, and a coloured
            // shadow there is a colour somebody ends up measuring.
            if arena.id == ArenaId::BROODMOTHER || arena.id == ArenaId::LAB {
                continue;
            }
            let p = of(arena.id);
            let (shade, light) = (Lch::of(p.shade), Lch::of(p.light));
            let name = arena.name;
            assert!(shade.c > 0.05, "{name}: the shadow fill went grey");
            let turn = (shade.h - light.h).abs();
            assert!(
                turn.min(1.0 - turn) > 0.02,
                "{name}: the shadow is the same colour as the light"
            );
        }
    }

    #[test]
    fn an_arena_colours_its_own_grass() {
        // The point of deriving the palette from the sky rather than naming ten
        // colours once: the same material belongs to the place it is in. Not so
        // far that it stops being grass -- that is the test above -- but far
        // enough to see.
        let meadow = of(ArenaId::HORNBACK).of(Material::Grass);
        let dusk = of(ArenaId::PAIR).of(Material::Grass);
        let apart: f32 = meadow.iter().zip(dusk).map(|(a, b)| (a - b).abs()).sum();
        assert!(
            apart > 0.03,
            "grass is the same everywhere: {meadow:?} {dusk:?}"
        );
    }
    #[test]
    fn the_bank_s_marks_are_held_below_one_and_off_the_turf() {
        for arena in sim::arena::all() {
            let p = of(arena.id);
            for (name, c) in [
                ("trodden", p.bank_trodden()),
                ("hollow", p.bank_hollow()),
                ("heave", p.bank_heave()),
                ("flattened", p.bank_flattened()),
                ("down", p.down()),
                ("bone", p.bone()),
                ("stain", p.bone_stain()),
            ] {
                assert!(
                    c.iter().all(|v| (0.0..=1.0).contains(v)),
                    "{} {name}: {c:?}",
                    arena.name
                );
            }
            let l = |c: [f32; 3]| Lch::of(c).l;
            assert!(l(p.bank_hollow()) < l(p.bank_trodden()), "{}", arena.name);
            assert!(l(p.down()) > l(p.bank_hollow()), "{}", arena.name);
            assert!(l(p.down()) < 0.9, "{} down is near white", arena.name);
            assert!(l(p.bone()) > l(p.bone_stain()), "{}", arena.name);
        }
    }
}
