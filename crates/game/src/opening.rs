//! **The first frame a new player sees draws them in.** It is never the world
//! assembling.
//!
//! The valley is streamed in by render frames (`crate::stream`): a place and
//! forty-eight boxes a frame, three milliseconds of it, which is right in
//! play and was also what the first view was made of -- a white void, then a
//! lake, then the far wall, over a hundred and fifty frames (twenty seconds
//! on a software rasteriser).
//!
//! So the opening is a **hold**: a plain dark cover over the picture, saying
//! how far along it is, while the grown bodies are made (`crate::load`) and
//! the first view is built whole (`stream::Pace::OPENING`: the same pass with
//! no caps on how much, everything within reach of the camera the fighter
//! really looks from, over as many frames as it takes), then while the pipelines that view asked for compile
//! (`crate::warm`'s primers and every new kind of box) and the character
//! models that view draws arrive (the seats' own and the lying hunter: in a
//! browser they come over the network), and only then does the cover lift
//! (`view::opening`). The simulation does not run behind it (offline), so the
//! player's first second is the first second they see. Mid-play streaming is
//! unchanged and keeps its caps.
//!
//! The pipelines are asked of the render world's own cache, which the main
//! world cannot read: a flag set there is shared across. On the web, where a
//! frame itself waits for a compile, the flag is simply true at once.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::view::RenderLayers;
use bevy::render::{Render, RenderApp, RenderSet};
use sim::state::MAX_PLAYERS;
use view::opening::{lifts, settle};

use crate::stream::Stream;

#[derive(Resource, Default)]
pub struct Hold {
    /// The camera has been put where the fighter looks from at least once.
    pub camera_driven: bool,
    /// The cover is up: nothing is simulated behind it.
    held: bool,
    /// The camera looks at [`UNSEEN`] and nothing of the world.
    blank: bool,
    /// How long the first view took to build, in milliseconds.
    pub built_ms: f32,
    /// The cover is up for a creature whose file was not in yet.
    fetching: bool,
    frames: u32,
    /// Frames on end with everything the view needs there.
    settled: u32,
    waited: f32,
    began: Option<f32>,
    lifted: bool,
}

impl Hold {
    /// Whether the opening is still going on.
    pub fn held(&self) -> bool {
        self.held
    }

    /// Whether the world is not being drawn at all.
    pub fn blank(&self) -> bool {
        self.blank
    }

    /// Another map is about to be built: the cover goes up again, and the
    /// camera has yet to be put where that one starts.
    pub(crate) fn again(&mut self) {
        *self = Hold::default();
    }

    /// Whether the cover has been lifted on this world.
    pub fn lifted(&self) -> bool {
        self.lifted
    }
}

/// The layer the camera looks at while the world is being built behind the
/// cover: only the warm-up's primers are on it (`crate::warm`), so nothing
/// else is drawn, nor any shadow, on frames nobody can see.
pub const UNSEEN: usize = 29;

#[derive(Resource, Clone)]
struct PipelinesIdle(Arc<AtomicBool>);

#[derive(Component)]
pub struct Cover;

/// What the cover says: how far along the build is.
#[derive(Component)]
pub struct Words;

pub struct OpeningPlugin;

impl Plugin for OpeningPlugin {
    fn build(&self, app: &mut App) {
        let idle = Arc::new(AtomicBool::new(false));
        app.init_resource::<Hold>()
            .insert_resource(PipelinesIdle(idle.clone()))
            .add_systems(Startup, spawn_cover)
            // Before the interface is laid out, so the cover is up in the same
            // picture the new map is first missing from.
            .add_systems(
                PostUpdate,
                hold.before(bevy::ui::UiSystem::Layout)
                    .before(bevy::render::view::VisibilitySystems::CheckVisibility),
            );
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .insert_resource(PipelinesIdle(idle))
                .add_systems(Render, note_pipelines.in_set(RenderSet::Cleanup));
        }
    }
}

fn note_pipelines(cache: Res<PipelineCache>, idle: Res<PipelinesIdle>) {
    idle.0.store(
        cache.waiting_pipelines().next().is_none(),
        Ordering::Relaxed,
    );
}

fn spawn_cover(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.05, 0.06, 0.08)),
            GlobalZIndex(i32::MAX - 1),
            Cover,
            Name::new("the opening's cover"),
        ))
        .with_child((
            Text::default(),
            TextFont::from_font_size(18.0),
            TextColor(Color::srgb(0.62, 0.66, 0.72)),
            Words,
        ));
}

/// The landing menu looks into the pit. Starting Story moves the eye
/// hundreds of metres to the upper road on the very same atlas. Wait
/// for the new camera on either cut, even when terrain tiles are cached.
pub(crate) fn story_cut(was: &mut bool, now: bool, stream: &mut Stream, hold: &mut Hold) {
    if *was != now {
        *was = now;
        stream.reopen_view();
        hold.again();
    }
}

/// Only a live crossing needs the missing two days accounted for.
/// A saved graduate waking at camp hasn't just made the trip again.
#[derive(Default)]
struct Crossings {
    story: bool,
    summit: bool,
    on_road: bool,
}

impl Crossings {
    fn observe(&mut self, summit: bool, arrived: bool) {
        self.on_road = arrived && (self.summit || self.on_road);
        self.summit = summit;
    }
}

const ROAD: &str = "Two days later, the relief party reaches Harrowgate.";
const READ_ROAD: f32 = 3.0;

/// Raise the cover while the valley's first view is not built and warm;
/// lower it for good once it is.
#[allow(clippy::too_many_arguments)] // A Bevy system: one argument per resource it reads.
fn hold(
    sim: Res<crate::Sim>,
    mut st: ResMut<Stream>,
    mut crossings: Local<Crossings>,
    maps: Res<crate::still::Maps>,
    idle: Res<PipelinesIdle>,
    loading: Res<crate::load::Loading>,
    bodies: Option<Res<crate::beast::Bodies>>,
    mut words: Query<(&mut Text, &mut TextColor), With<Words>>,
    rigs: Res<crate::models::Rigs>,
    hunter: Res<crate::hunter::Hunter>,
    real: Res<Time<Real>>,
    mut hold: ResMut<Hold>,
    mut cover: Query<&mut Node, With<Cover>>,
    eye: Query<Entity, With<crate::MainCamera>>,
    mut commands: Commands,
) {
    // The menu chooses Story after the Update camera pass. Rearm the
    // cover here, before the next tick, and wait for the new camera.
    story_cut(
        &mut crossings.story,
        crate::story::active(&sim),
        &mut st,
        &mut hold,
    );
    crossings.observe(
        sim.playing.is_none() && sim.camp.is_some() && sim::underfall::is(sim.cur.arena),
        sim.playing.is_none() && sim.cur.harrow_hunt_laid(),
    );
    // A place come to before its creature's file, a hunt as much as the
    // valley: the cover goes up, and stays until the creature is there.
    let lacks = bodies.is_some_and(|b| crate::beast::lacks_bodies(&sim.cur, &b));
    if lacks && !hold.fetching && !(loading.given_up() && loading.done()) {
        *hold = Hold {
            camera_driven: hold.camera_driven,
            fetching: true,
            ..Hold::default()
        };
    }
    // Only the valley is streamed: a fight alone has no view to wait for.
    let streamed = !sim.cur.valley.on || st.is_opened();
    let wanted = (sim.cur.valley.on || hold.fetching) && !hold.lifted;
    let mut held = wanted;
    if wanted && hold.began.is_none() {
        hold.began = Some(real.elapsed_secs());
    }
    if wanted && crossings.on_road {
        for (mut text, mut colour) in &mut words {
            if text.0 != ROAD {
                text.0 = ROAD.into();
            }
            colour.0 = Color::srgb(0.92, 0.86, 0.71);
        }
    } else if wanted && crate::dev_mode() {
        let (places, boxes, tiles) = st.loaded();
        let pieces = loading.pieces as usize + places + boxes + tiles;
        let said = if lacks || !loading.bodies_grown() {
            format!("Growing the creatures: {pieces} built")
        } else if !streamed {
            format!("Building the valley: {pieces} pieces")
        } else {
            format!("Almost there: {pieces} pieces built")
        };
        for (mut text, mut colour) in &mut words {
            colour.0 = Color::srgb(0.62, 0.66, 0.72);
            if text.0 != said {
                text.0.clone_from(&said);
            }
        }
    } else if wanted {
        // Keep the mark still. Only its brightness changes, even when
        // individual terrain passes take longer than a frame.
        let alpha = 0.66 + 0.26 * (real.elapsed_secs() * 3.).sin();
        for (mut text, mut colour) in &mut words {
            if text.0 != ". . ." {
                text.0 = ". . .".into();
            }
            colour.0 = Color::srgba(0.62, 0.66, 0.72, alpha);
        }
    }
    if wanted && streamed && loading.done() {
        hold.frames += 1;
        hold.waited += real.delta_secs();
        let w = &sim.cur;
        let models = hunter.arrived(w)
            && (0..MAX_PLAYERS).all(|i| {
                let class = w.players[i].class;
                !w.is_present(i) || !crate::models::drawn(class) || rigs.ready(i, class)
            });
        hold.settled = settle(hold.settled, models && maps.is_current());
        let idle = idle.0.load(Ordering::Relaxed);
        let read =
            !crossings.on_road || real.elapsed_secs() - hold.began.unwrap_or_default() >= READ_ROAD;
        if read && lifts(hold.settled, idle, hold.waited) {
            crossings.on_road = false;
            hold.lifted = true;
            hold.fetching = false;
            held = false;
            crate::platform::log(&format!(
                "opening: cover lifts {} frames after the view was built, held {:.0} ms{}",
                hold.frames,
                (real.elapsed_secs() - hold.began.unwrap_or(0.0)) * 1000.0,
                match (models, idle) {
                    (true, true) => "",
                    (false, _) => " (models not loaded: gave up)",
                    (true, false) => " (pipelines not idle: gave up)",
                }
            ));
        }
    }
    if !sim.cur.valley.on && !hold.fetching {
        // A world with no map to stream has nothing to wait for; the next
        // valley is opened afresh.
        hold.lifted = false;
        hold.frames = 0;
        hold.settled = 0;
        hold.waited = 0.0;
        hold.began = None;
    }
    hold.held = held;
    // The world is drawn again once all of it is there, so that the settled
    // frames before the cover lifts draw it, shadows and all.
    let blank = held && !(streamed && loading.done());
    if blank != hold.blank {
        hold.blank = blank;
        for eye in &eye {
            if blank {
                commands.entity(eye).insert(RenderLayers::layer(UNSEEN));
            } else {
                // Put on the world's own layer, never the component taken off:
                // the renderer keeps the last one it was given for a camera
                // that has none, and with it every light was on another layer
                // than the picture (the town had no sun, 2026-12-24).
                commands.entity(eye).insert(RenderLayers::layer(0));
                crate::platform::log("opening: the world is built, and drawn");
            }
        }
    }
    for mut node in &mut cover {
        node.display = if held { Display::Flex } else { Display::None };
    }
}

#[test]
fn only_the_live_summit_crossing_gets_the_road_caption() {
    let mut cuts = Crossings::default();
    cuts.observe(false, true);
    assert!(!cuts.on_road, "a save opens straight into camp");
    cuts.observe(true, false);
    assert!(!cuts.on_road);
    for _ in 0..4 {
        cuts.observe(false, true);
        assert!(cuts.on_road);
    }
    cuts.on_road = false;
    cuts.observe(false, true);
    assert!(!cuts.on_road, "the next load must not repeat the crossing");
}
