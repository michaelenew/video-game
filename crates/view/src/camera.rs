//! Third-person follow camera.
//!
//! The camera hovers behind the fighter and the player owns it. Aim is the
//! camera: where you look is where you are pointed, and where you are pointed
//! is where your attacks go.
//!
//! This replaced an auto-framing rig that sat perpendicular to the line between
//! the two fighters and kept both in profile. That rig was a good idea under a
//! control scheme where nothing needed mouse-look -- but it was a *consequence*
//! of that scheme, not an independent choice, and once attacks are aimed the
//! premise is gone. It also only ever made sense for 1v1; framing "both
//! fighters" means nothing in coop against four monsters.
//!
//! Four rules keep it honest:
//!
//! **The camera points at the thing you are aiming at**, which `sim::aim` has
//! already solved from the fighter's own cast origin. Not along the look axis:
//! *at the point*. That is what makes the middle of the screen the place an
//! area ability lands, and it is why **the crosshair is always exactly at the
//! centre of the screen** — a reticle that wandered would read as the aim
//! slipping out of the player's hands, and the reticle is the one thing on
//! screen they are deliberately holding still.
//!
//! The eye is therefore free to sit wherever frames the fight best, which is
//! **directly behind the fighter and well above their head**. Directly behind
//! matters: an eye slid to one shoulder turns the whole view sideways once the
//! camera points at the target, so `W` stops walking up the screen. Kept on the
//! centre line, the only parallax left is vertical, and it costs a few degrees
//! of pitch and nothing at all of bearing.
//!
//! Well above their head is what puts the fighter in the **lower part of the
//! frame** rather than sitting on the reticle. Both are on the ground and the
//! fighter is nearer, so a higher eye separates them: the gap between the two
//! grows with eye height and with how far out the aim is. At chest height they
//! coincide, which is what the first attempt at this looked like and why the
//! view felt cramped.
//!
//! That second term is the one to keep hold of, because it is what the whole
//! rig runs into. **How far out the aim is falls away as the player looks
//! down**: the crosshair sits where the aim ray meets the ground, which is
//! seven metres ahead at ten degrees down and barely one at forty-five. So the
//! separation the camera is trying to open up is being closed by the aim
//! itself, and past a certain angle no eye on the sphere can open it again --
//! the most any of them can manage is `atan(mark / radius)`. From there the
//! fighter rides up the screen toward the crosshair whatever the rig does,
//! which is exactly the walk the floor zone asks for, arriving early because
//! the geometry ran out rather than because a zone boundary said so.
//!
//! An earlier pass tried the other arrangement -- orbit the cast origin itself,
//! so the eye sits *on* the line and the parallax is zero. It works, and it
//! looks terrible: the cast origin is chest height, so the camera ends up at
//! chest height, the horizon climbs to the top of the frame and you cannot see
//! the arena you are fighting in. Zero parallax is not worth a view from a
//! fighter's sternum.
//!
//! **The screen looks where the mouse points.** Screen centre is simply the
//! look direction. It used to be a point pinned flat at the fighter's own
//! height a fixed distance ahead, so pitch swung the eye around while the
//! middle of the screen stayed put -- which meant you could not aim at the
//! ground near your feet and could not push the reticle out either. The only
//! thing the mouse changed was how obliquely you saw the same spot.
//!
//! **Yaw and pitch are never smoothed.** They are the mouse, and a smoothed
//! mouse feels broken in a way players cannot name but immediately dislike.
//! Only the focus *position* is smoothed, so the camera glides over the
//! character's steps instead of jittering with them.
//!
//! **The camera is not in the snapshot.** Both angles reach the simulation as
//! input (see `sim::Input::aim` and `pitch`), so gameplay agrees across peers
//! without the camera itself being rolled back. What is drawn stays
//! renderer-local.
//!
//! **The camera points at the thing you are aiming at.** Not along the look
//! axis -- *at the point*, which `sim::aim` has already solved. Those would be
//! the same direction only if the eye sat exactly on the ability's line, and it
//! does not: it is lifted well above the fighter's head, because that is what
//! puts the fighter in the lower part of the frame instead of on the reticle.
//!
//! Pointing at the target absorbs that lift into the *view* rather than into
//! the reticle. **The crosshair is always exactly at screen centre**, because a
//! reticle that moved would read as the aim slipping out of the player's hands
//! -- and the reticle is the one thing in the frame they are holding still on
//! purpose. What moves instead is the world, by the parallax angle, and only as
//! the target's distance changes.

pub mod sight;

/// How far ahead the point the camera is aimed at is put. Any distance does --
/// it is a direction being expressed as a point, because that is what a look-at
/// transform wants -- but far enough out that single-precision rounding on it
/// cannot wobble the bearing.
const SIGHT: f32 = 100.0;

/// How far above the floor under it the eye may come.
const FLOOR_CLEARANCE: f32 = 0.3;

/// Where to put the camera this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Framing {
    pub eye: [f32; 3],
    /// The point at the centre of the screen: what the player is aiming at.
    pub look_at: [f32; 3],
    /// How far the rig has climbed into the fighter's own head, 0 to 1.
    ///
    /// Past about half, the eye is inside the body and the renderer has to stop
    /// drawing it -- see `sky_start`. Reported as a fraction rather than a flag
    /// so the model can fade instead of popping.
    pub first_person: f32,
    /// How much of the fighter's own body to take away, 0 to 1.
    ///
    /// Two separate reasons to stop drawing it, and the stronger one wins.
    /// **Only one of them can reach 1**, and which one is the whole rule:
    ///
    /// It goes **translucent as it comes up on the crosshair**, because a body
    /// the player is trying to aim past is worse than no body at all, and the
    /// reticle is the one thing on screen they are holding still on purpose.
    /// This one is capped at [`Zones::crosshair_dim`]: it is a dim, and it
    /// stays a dim however squarely the head sits under the reticle. A fighter
    /// who vanished outright with the camera still a full arm behind them would
    /// take their own position with them, and where you are standing is what
    /// every spacing decision in the game is made from.
    ///
    /// It goes **fully away when the eye gets close**, measured as a plain
    /// distance to the body rather than as a zone. That matters: the eye can
    /// end up against the fighter's back with the aim pointed nowhere near the
    /// sky -- a wall behind them pulls the arm in, and then the whole frame is
    /// the inside of a shoulder. Distance catches that, and a zone never could.
    /// Because this is the only reason allowed to take the whole body, the body
    /// disappears exactly when the eye is close enough that there was nothing
    /// to see anyway.
    pub hidden: f32,
    /// The second of those two reasons alone: the eye close to the body. What
    /// a body that is mostly under water is taken away by (`game`): the dim
    /// for the crosshair is for seeing past a body stood over the reticle,
    /// and a swimmer is a head and two arms.
    pub crowding: f32,
}

impl Framing {
    /// How much of the followed body to take away, given whether it is
    /// swimming: [`Framing::hidden`], but a swimmer only for [`Framing::crowding`].
    pub fn hidden_of(&self, afloat: bool) -> f32 {
        if afloat { self.crowding } else { self.hidden }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RigConfig {
    /// Height above the fighter's feet that the arm pivots around.
    ///
    /// Not a framing number any more -- the framing is solved from the zones.
    /// This is the point the follow smoothing chases and the point the
    /// occlusion march starts from, and it wants to be inside the body so that
    /// standing on a platform does not read as standing inside one.
    pub look_height: f32,
    /// Fraction of the remaining position error closed per tick.
    pub smoothing: f32,
    /// Vertical field of view, in radians.
    ///
    /// The rig needs it because the zones are written in *screen fractions*,
    /// and turning a fraction of the screen into an angle is exactly what a
    /// field of view is. It follows that widening the view swings the eye down:
    /// the same fraction of a wider picture is a bigger angle, and the way to
    /// open an angle between the fighter and the crosshair without moving off
    /// the sphere is to come round flatter.
    pub fov: f32,
}

impl Default for RigConfig {
    fn default() -> Self {
        RigConfig {
            look_height: 1.25,
            smoothing: 0.35,
            fov: 58.0_f32.to_radians(),
        }
    }
}

/// The camera's zones, as tuned.
///
/// Angles in radians, negative below the horizon. Screen positions as fractions
/// from the bottom, so the crosshair is at one half by definition.
///
/// Read fresh from the Oven every frame, so the sliders move the camera while
/// you are watching it. The *values* are knobs; the **shape** -- which zones
/// exist and what each one is trying to achieve -- is the code below and is
/// deliberately not configurable. A waypoint is a design decision.
/// The camera's zones, as tuned.
///
/// A read-only view of the same Oven numbers `sim::camera` places the eye from.
/// **The shape lives in the simulation now**, because the crosshair is the aim
/// and the aim starts at the eye — see `sim::camera` for why that reversal
/// happened and what it cost. What is left here is the handful of numbers only
/// the renderer needs, plus the boundaries, so that tests and callers can ask
/// about zones without reaching into the Oven.
#[derive(Clone, Copy, Debug)]
pub struct Zones {
    /// Straight down is a quarter turn; the rig stops short of it. Not
    /// squeamishness: at the pole the fighter's own vertical plane stops being
    /// defined and the camera has nothing left to be behind.
    pub down_limit: f32,
    pub up_limit: f32,
    /// Below this the view tilts down toward the fighter's own feet.
    pub floor_from: f32,
    /// Above this the sphere starts moving from the feet to the head.
    pub neutral_to: f32,
    /// Above this the eye is the fighter's own.
    pub head_lock: f32,
    /// How far out the eye rides below the horizon, in metres.
    pub sphere: f32,
    /// What that shrinks to once the eye is the fighter's own.
    pub head_sphere: f32,
    /// Where the feet sit through the neutral zone.
    pub feet_neutral: f32,
    /// Where the feet have reached at the bottom of the range.
    pub feet_floor: f32,
    /// How far under the crosshair the top of the head rides at level.
    pub head_gap: f32,
    /// How close the eye may get before the fighter's own body stops being
    /// drawn at all, in metres.
    pub fade_near: f32,
    /// The most of the body the **crosshair** reason may ever take, 0 to 1.
    ///
    /// A dim rather than a disappearance. Coming up on the reticle is a reason
    /// to see *through* somebody, not a reason for them to stop existing --
    /// see [`Framing::hidden`].
    pub crosshair_dim: f32,
    /// How far below the horizon the view starts, before anybody has touched
    /// the mouse. Positive, like the other boundaries here.
    pub start_below: f32,
}

impl Zones {
    pub fn tuned() -> Zones {
        use sim::oven::{ViewKnob as V, view};
        let deg = |k| (view(k) as f32).to_radians();
        let pct = |k| view(k) as f32 / 100.0;
        let metres = |k| sim::Fx::from_raw(view(k)).to_f32_for_render();
        Zones {
            down_limit: deg(V::LookDownLimit),
            up_limit: deg(V::LookUpLimit),
            floor_from: deg(V::FloorZoneFrom),
            neutral_to: deg(V::NeutralZoneTo),
            head_lock: deg(V::HeadLockAt),
            sphere: metres(V::Sphere),
            head_sphere: metres(V::HeadSphere),
            feet_neutral: pct(V::FeetNeutral),
            feet_floor: pct(V::FeetFloor),
            head_gap: pct(V::HeadGapLevel),
            fade_near: metres(V::FadeNear),
            crosshair_dim: pct(V::CrosshairDim),
            start_below: deg(V::StartPitch),
        }
    }

    /// Where the rig rests: the middle of the neutral zone, so there is room to
    /// steer either way without leaving it.
    pub fn neutral_pitch(&self) -> f32 {
        -(self.floor_from + self.neutral_to) * 0.5
    }

    /// Where the camera points before anybody has touched the mouse. Negative,
    /// like every pitch here: below the horizon.
    ///
    /// Its own number rather than [`Zones::neutral_pitch`], which it used to
    /// borrow. That one is a *fact about the zones* -- the middle of the
    /// neutral band -- and the middle is not where a match should open. The eye
    /// rides further out the further down you look, so the opening angle is
    /// what decides whether the first thing you see is your own fighter in an
    /// arena or a patch of floor with your shield across it. Those are two
    /// different questions and they wanted two different numbers.
    pub fn start_pitch(&self) -> f32 {
        -self.start_below
    }

    /// How far the eye has walked into the fighter's own head.
    fn first_person(&self, pitch: f32) -> f32 {
        if pitch <= 0.0 {
            0.0
        } else {
            (pitch / self.head_lock).min(1.0)
        }
    }
}

/// Stateful camera. The only state is the smoothed focus point; aim is passed
/// in fresh every frame because it belongs to the player, not to the rig.
#[derive(Debug)]
pub struct CameraRig {
    cfg: RigConfig,
    focus: [f32; 3],
    initialised: bool,
    /// How much of the arm geometry is letting through, eased on the way
    /// out: see [`ARM_OUT`].
    clear: f32,
    /// What steep land behind has done to it ([`room_under_steep`]), eased both
    /// ways: see [`LAND_IN`].
    steep: (f32, f32),
    /// How far a plate of broken ground under the eye has lifted it, followed
    /// at [`PERCH_UP`] and [`PERCH_DOWN`].
    perch: f32,
    /// How far the arm has opened out for a fighter floored by a blow, 0 to 1:
    /// see [`FLOORED_BACK`].
    floored: f32,
}

/// **A floored fighter is kept in the picture, and the eye stays on the
/// crosshair's ray.** Thrown by a charge, the body goes back toward the
/// camera and lies under the animal that threw it; with the arm at its usual
/// length the head of the animal fills the frame and the fighter is under the
/// bottom edge of it (the blind review of the first hunt's charge,
/// 2026-12-31). While the fall is on (`Surroundings::floored`), the arm is
/// opened by this share of its length **along the line of sight**: the eye is
/// drawn back along the ray from the reticle through itself, `-look`, and
/// never up or sideways.
///
/// The geometry is why. What a shot leaves from is the aimed-from eye
/// (`sim::camera`, which `aim.rs` starts every ability at), and the aim is the
/// ray out of it through the crosshair. Moving the drawn eye along that same
/// ray changes what is in front of it and nothing about where the reticle
/// points: the perpendicular distance between the drawn eye and the aim ray is
/// zero whatever the share is (`tests/floored.rs`). A vertical lift, which
/// this also did (1.0 m, 2027-01-02), moves the ray parallel to itself, so
/// for as long as the lift is eased out the reticle is a metre off what the
/// shot hits, and the view lurches when the fighter gets up: the reviewers
/// saw it as the fighter teleporting along the animal's side. Pulling back
/// along the ray only scales the picture, so the way out can be slow: the
/// share is eased in at [`FLOORED_IN`] and out at [`FLOORED_OUT`] per tick
/// (about a third of a second), and neither edge of a fall is a jump. Only the
/// floor can part the eye from the ray (it holds the eye over the ground,
/// below), and not a fighter standing on it.
const FLOORED_BACK: f32 = 0.6;
const FLOORED_IN: f32 = 0.2;
const FLOORED_OUT: f32 = 0.1;

/// How fast the arm comes in for steep land behind, and goes out again, per tick:
/// half the way in a tenth of a second.
const LAND_IN: f32 = 0.1;

/// How fast the drawn eye follows a plate of broken ground it is over, up and
/// down, in metres a second: what the shared rule raises it at, roughly.
const PERCH_UP: f32 = 7.0;
const PERCH_DOWN: f32 = 2.0;
/// The most the eye so followed stands over the fighter's middle, to each
/// metre it is behind them.
const PERCH_STEEPEST: f32 = 0.65;

/// How fast the arm lets go again, per tick, once geometry that pulled it in
/// is out of the way. The pull-in itself is immediate -- anything slower puts
/// the eye inside the rock for the frames it takes -- but the way back out is
/// eased: on a course an island crosses the arm every few seconds, and an arm
/// that snapped back out as well pumped the view in and out each time
/// (2026-10-04, from play: "the camera jumped on me").
const ARM_OUT: f32 = 0.15;

impl CameraRig {
    /// Track the player's field of view.
    ///
    /// Projection only. The **framing** is measured against its own tuned field
    /// of view rather than this one, so that widening your view does not move
    /// your aim -- see `sim::camera`. A wider setting therefore shows more of
    /// the arena and puts the fighter at a slightly different place on screen,
    /// which is what a wider view is.
    /// **The world's coordinates moved by `by`** under the camera: the
    /// valley moved into another place's (`sim::valley::open`). The smoothed
    /// focus moves with them, so the picture does not.
    pub fn shift(&mut self, by: [f32; 3]) {
        for (f, d) in self.focus.iter_mut().zip(by) {
            *f += d;
        }
    }

    /// Where the camera is looking from round: the smoothed focus, at the
    /// followed fighter. What the renderer cuts a tree away round the line
    /// to (`game::grove`).
    /// How much of the arm the geometry has left, 0 to 1 (a measure).
    pub fn arm_fraction(&self) -> f32 {
        self.clear
    }

    pub fn focus(&self) -> [f32; 3] {
        self.focus
    }

    pub fn set_fov(&mut self, radians: f32) {
        self.cfg.fov = radians;
    }

    pub fn new(cfg: RigConfig) -> CameraRig {
        CameraRig {
            cfg,
            focus: [0.0, 0.0, 0.0],
            initialised: false,
            clear: 1.0,
            steep: (1.0, 0.0),
            perch: 0.0,
            floored: 0.0,
        }
    }

    /// How far the arm is opened out for a floored fighter, 0 to 1 (a measure).
    pub fn floored_fraction(&self) -> f32 {
        self.floored
    }

    /// Advance the rig and return where to put the camera.
    ///
    /// `yaw` and `pitch` are radians; `yaw` uses the same convention as the
    /// simulation -- zero looks down positive X, increasing swings toward
    /// positive Z -- so the direction the player aims and the direction their
    /// attacks travel are the same number.
    ///
    /// The camera is pointed straight down the look axis -- there is no aim
    /// point to hand it any more. The eye is placed by the same two angles the
    /// aim is made of, so screen centre *is* the look direction, and the
    /// crosshair sits exactly in the middle of the screen by construction
    /// rather than by correction.
    ///
    /// `dt` is real seconds, so the camera stays frame-rate independent even
    /// though the simulation is fixed-step.
    pub fn update(&mut self, dt: f32, player: [f32; 3], yaw: f32, pitch: f32) -> Framing {
        self.update_around(dt, player, yaw, pitch, Surroundings::default())
    }

    /// The same, with a creature in the arena.
    ///
    /// It is handled by the two rules the rig already has rather than by a
    /// third. Beside it, the animal is **geometry**: the arm marches back and
    /// stops short, the same as it does for a wall. Standing on it, the animal
    /// is a **surface**: the eye rests on its back and rides along, the same as
    /// it does on the floor.
    ///
    /// Which of the two applies is not a judgement call, it is whether the
    /// fighter is on it -- and getting that wrong is very visible. Treating it
    /// as geometry while riding jams the camera against the rider's back,
    /// because an arm pointing backwards from someone standing on an animal
    /// goes straight into the animal. Treating it as a surface while beside it
    /// would let the camera sit inside its ribs.
    pub fn update_around(
        &mut self,
        dt: f32,
        player: [f32; 3],
        yaw: f32,
        pitch: f32,
        around: Surroundings<'_>,
    ) -> Framing {
        let beasts = around.beasts;
        // The mouse is only half of where they are looking. The other half is
        // whatever has turned underneath them, which the simulation has already
        // spent on their facing and on their aim -- see `Surroundings::carried`.
        let yaw = yaw + around.carried;
        let target = [player[0], player[1] + self.cfg.look_height, player[2]];

        let fresh = !self.initialised;
        if fresh {
            self.focus = target;
            self.initialised = true;
        }
        let smoothing = smoothing_for(self.cfg.smoothing, dt);
        for (axis, want) in self.focus.iter_mut().zip(target.iter()) {
            *axis += (want - *axis) * smoothing;
        }

        let zones = Zones::tuned();
        let pitch = pitch.clamp(-zones.down_limit, zones.up_limit);
        // How far into the head the arm has gone -- less whatever the
        // simulation's bubble has let it back out of the head again, off the
        // ground (`sim::camera::let_out_share`). An eye let back out is an eye
        // in third person: the floor and the walls behind it are its business
        // again, exactly as they are looking level.
        let let_out = sim::camera::let_out_share(
            sim::Input::looking_at(0, 0, crate::pitch_from_radians(pitch)).pitch_turns(),
            fx_of(around.aloft),
            fx_of(around.clear),
        )
        .to_f32_for_render();
        let sky = zones.first_person(pitch) * (1.0 - let_out);

        // **Where the eye goes is not decided here.** It is decided by
        // `sim::camera`, because the crosshair is the aim and the aim is a ray
        // out of the eye -- so the eye has to be a number both machines agree
        // on. Asking for it rather than working it out again is the only way
        // the drawn eye and the aimed-from eye can be guaranteed to be the same
        // point, and if they were not the reticle would quietly stop meaning
        // what it says.
        let feet = self.focus[1] - self.cfg.look_height;
        let along = [yaw.cos(), yaw.sin()];
        let body = crate::fx(sim::tuning::body_height());
        let look = sim::Input::looking_at(
            0,
            crate::aim_from_radians(yaw),
            crate::pitch_from_radians(pitch),
        );
        let stood = sim::V3::new(fx_of(self.focus[0]), fx_of(feet), fx_of(self.focus[2]));
        // Held under a cave's vault exactly as the aimed-from eye is, so the
        // two stay one point there too.
        let eye = sim::camera::eye_for_drawing(
            stood,
            look,
            fx_of(around.aloft),
            fx_of(around.clear),
            around.over,
            &around.arena,
        );
        let (back, up) = (
            -((eye.x.to_f32_for_render() - self.focus[0]) * along[0]
                + (eye.z.to_f32_for_render() - self.focus[2]) * along[1]),
            eye.y.to_f32_for_render() - feet,
        );

        let mut offset = [
            -along[0] * back,
            feet + up - self.focus[1],
            -along[1] * back,
        ];

        // The floor is not one of the arena's solids -- it is a plane the simulation handles
        // separately -- so it has to be handled by hand, and *how* matters.
        //
        // Look up far enough and the arm wants to swing below the ground. The
        // wrong answer, which this used to do, is to shorten the arm: that
        // hauls the camera in toward the fighter's head while its height never
        // changes, so the rig reads as a pole of fixed length with the camera
        // sliding down it. The right answer is to let the camera settle onto
        // the ground and ride along it, keeping its distance.
        //
        // It stops applying once the rig is climbing into the head: up there
        // the eye is at the fighter's eyes, which is above the floor by
        // definition, and a clamp that still fired would be fighting the climb.
        //
        // **Under the feet, not over the eye.** A creature's back counts only
        // where it is no higher than the fighter's feet (and a step's slack, for
        // a back that tilts under a rider): a bird passing a few metres over the
        // eye is not a floor, and taking it for one put the camera on its back.
        //
        // **The floor is the terrain's, not a plane at zero.** A place's own
        // floor is at zero only in its own coordinates: the roost's is the
        // Needle's dome, and a fall off it took the eye down to nought and
        // left it there while the fighter fell three hundred metres
        // (2026-10-20, from play). So it is whatever is under the eye no
        // higher than the fighter's feet -- the land, or a top they could be
        // standing level with.
        let ceiling = fx_of(feet + body * 0.5);
        let over = sim::V3::new(
            fx_of(self.focus[0] + offset[0]),
            fx_of(feet),
            fx_of(self.focus[2] + offset[2]),
        );
        // **Land too steep to walk up, behind, is a wall** and not a floor to
        // ride over (2026-12-24, filmed: sliding down a bank, the eye was
        // lifted twenty metres over the fighter by the bank nine metres
        // behind; standing under the valley's cliffs, a hundred). The arm comes
        // in for it, as it does for any wall.
        // Eased both ways: the eye rides over the land wherever it is on the way
        // in, so there is nothing for it to be inside meanwhile, and a turn
        // across a bank would else throw it metres in a frame.
        let mut still = around.arena;
        still.heave.line = 0;
        // Nor is broken ground asked for this: its plates are the shared
        // eye's to clear (`sim::camera::Over`), and pulling the drawn arm in
        // for them as well would part it from the aimed one.
        let (steep, walled) = room_under_steep(self.focus, feet, offset, &still);
        let ease = if fresh {
            1.0
        } else {
            smoothing_for(LAND_IN, dt)
        };
        self.steep.0 += (steep - self.steep.0) * ease;
        self.steep.1 += (walled - self.steep.1) * ease;
        let (steep, walled) = self.steep;
        // **A plate under the eye** is taken apart from the floor it rose
        // from, and followed rather than obeyed: its edge is a sheer step, and
        // a clamp on it was a jump of metres as the eye crossed one.
        let ground = still.floor_below(over).to_f32_for_render();
        let plated = around.arena.floor_below(over).to_f32_for_render();
        let underfoot = beasts.iter().flatten().fold(ground, |floor, b| {
            b.top_under(over, ceiling)
                .map_or(floor, |top| floor.max(top.to_f32_for_render()))
        });
        let lowest = underfoot + FLOOR_CLEARANCE;
        let asked = offset[1];
        offset[1] = offset[1].max((lowest - self.focus[1]) * (1.0 - sky));
        let perch = if plated > ground {
            ((plated + FLOOR_CLEARANCE - self.focus[1]) * (1.0 - sky) - offset[1]).max(0.0)
        } else {
            0.0
        };
        self.perch += if fresh {
            perch - self.perch
        } else {
            (perch - self.perch).clamp(-PERCH_DOWN * dt, PERCH_UP * dt)
        };

        // Arena geometry must never get between the camera and the fighter.
        // Pull the arm in rather than swinging it: the angle is the player's,
        // and a camera that takes the mouse away to dodge a wall is worse than
        // one that gets close to the character's back for a moment.
        //
        // Faded out with the climb for the same reason as the floor: an arm
        // that is already inside the fighter has nothing left to be blocked by,
        // and terrain shoving the view around is exactly what makes panning the
        // sky unpleasant in third person.
        // A creature you are standing on is not in your way -- and neither is
        // one you are standing *under*. The second follows the same reasoning
        // as the tiny minimum arm length: an arm that begins inside something
        // has nothing left to be blocked by, and clamping it anyway points the
        // camera at the back of the fighter's head while a dinosaur walks over
        // them, which is the one moment they most need to see.
        let inside_it = |b: &sim::Monster| {
            b.contains(
                sim::V3::new(
                    fx_of(self.focus[0]),
                    fx_of(self.focus[1]),
                    fx_of(self.focus[2]),
                ),
                fx_of(PADDING),
            )
        };
        let mut blockers: [Option<&sim::Monster>; sim::monster::MAX_MONSTERS] =
            [None; sim::monster::MAX_MONSTERS];
        // And a creature the camera passes through (`FightDecl::camera_passes`)
        // never is: a leg the size of a tower swinging through the arm on
        // every beat would yank the view in time with it. It is drawn cut
        // away instead.
        if !around.aboard {
            for (slot, b) in beasts.iter().enumerate().take(blockers.len()) {
                blockers[slot] = b
                    .as_ref()
                    .filter(|b| !lets_the_arm_through(b, self.focus) && !inside_it(b));
            }
        }
        // Open out for a fighter who is down (see `FLOORED_BACK`), before the
        // march, so a wall behind still takes the arm in.
        let down = if around.floored { 1.0 } else { 0.0 };
        self.floored += if fresh {
            down - self.floored
        } else {
            (down - self.floored)
                * smoothing_for(
                    if down > self.floored {
                        FLOORED_IN
                    } else {
                        FLOORED_OUT
                    },
                    dt,
                )
        };
        // Along the line of sight, from the eye: `-look` is back and, looking
        // up, down. The floor that holds the eye up (`lowest`) shortens the
        // opening rather than lifting the eye, which would part it from the
        // ray: an eye that cannot go further back just does not.
        let mut more = FLOORED_BACK
            * self.floored
            * (1.0 - sky)
            * (offset[0] * offset[0] + offset[1] * offset[1] + offset[2] * offset[2]).sqrt();
        let sink = pitch.sin();
        if sink > 1e-4 {
            let room = offset[1] - (lowest - self.focus[1]) * (1.0 - sky);
            more = more.min(room.max(0.0) / sink);
        }
        offset[0] -= pitch.cos() * along[0] * more;
        offset[2] -= pitch.cos() * along[1] * more;
        offset[1] -= sink * more;
        let want = lerp(
            unobstructed_fraction(self.focus, offset, &blockers, &around.arena, feet),
            1.0,
            sky,
        );
        if fresh || want < self.clear {
            self.clear = want;
        } else {
            self.clear += (want - self.clear) * smoothing_for(ARM_OUT, dt);
        }
        let clear = self.clear.min(lerp(steep, 1.0, sky));
        // The arm as it was asked for, where land took it in: what rode over
        // the land nine metres back is not carried to where the eye is now.
        offset[1] = lerp(offset[1], asked, walled);
        for axis in offset.iter_mut() {
            *axis *= clear;
        }
        if walled > 1e-3 {
            let at = |v: f32| fx_of(v);
            let under = still
                .relief_at(sim::V3::new(
                    at(self.focus[0] + offset[0]),
                    at(self.focus[1]),
                    at(self.focus[2] + offset[2]),
                ))
                .to_f32_for_render();
            offset[1] = offset[1].max((under + FLOOR_CLEARANCE - self.focus[1]) * (1.0 - sky));
        }
        // **A swimmer's eye stays over the water when the arm comes in**: what
        // it is pulled toward is under it. (`sim::camera::clear_afloat`; the
        // whole arm is already over.)
        if around.clear < 0.0
            && let Some(water) = around.arena.water_surface_at(stood)
        {
            let water = crate::fx(water);
            let over = crate::fx(sim::camera::eye_over_water()) * -around.clear.max(-1.0);
            offset[1] = offset[1].max(water + over - self.focus[1]);
        }

        // And never so far over them that they are under the bottom of the
        // screen.
        let room = offset[0].hypot(offset[2]) * PERCH_STEEPEST
            - (self.focus[1] + offset[1] - (feet + body * 0.5));
        offset[1] += (self.perch * clear).min(room.max(0.0));
        let mut eye = [
            self.focus[0] + offset[0],
            self.focus[1] + offset[1],
            self.focus[2] + offset[2],
        ];
        // **Never inside a rock** (2026-12-24, the climb's light carrying a body
        // past a corner by a hand's width). The focus trails the body, and the
        // arm has a least length, so close by a wall both can end in it. The
        // fighter's own chest is where the fighter is, and that is clear.
        if inside_geometry(eye, 0.0, &around.arena, None)
            && !inside_geometry(target, 0.0, &around.arena, None)
        {
            eye = target;
        }

        // The fighter's own body, taken away for either of the two reasons it
        // has to be. Measured on the eye the camera actually ended up at, so
        // that an arm pulled in by a wall counts the same as one that walked
        // into the head on purpose.
        let middle = [self.focus[0], feet + body * 0.5, self.focus[2]];
        let reach = (0..3)
            .map(|i| (eye[i] - middle[i]).powi(2))
            .sum::<f32>()
            .sqrt();
        // Gone by the time it is this close, and back in full not long after,
        // because the distance it is guarding against is a near-plane one: a
        // body half-faded at ordinary range is a bug, not a softer version of
        // the same idea.
        let crowding = 1.0 - ((reach - zones.fade_near) / (zones.fade_near * 0.5)).clamp(0.0, 1.0);
        // And how far the top of the head has come up toward the reticle. The
        // head rather than the whole body, because the body only ever reaches
        // the middle of the screen head first.
        let to_head = [back, body - up];
        let under = pitch - to_head[1].atan2(to_head[0].max(1e-4));
        let gap = 0.5 - (0.5 - under.tan() / (2.0 * (self.cfg.fov * 0.5).tan()));
        // Scaled by the cap, so the crosshair reason dims and never more. Full
        // transparency is `crowding`'s alone, and crowding is a near-plane
        // measurement -- which is what makes "gone" mean "the eye is inside
        // you" rather than "you drifted under the reticle".
        let covering =
            (1.0 - (gap / (2.0 * zones.head_gap).max(0.01)).clamp(0.0, 1.0)) * zones.crosshair_dim;
        // At the target, so screen centre *is* the target and the reticle never
        // has to move. Degenerate only if the two coincide, which cannot happen
        // while the eye is behind the fighter and the target is in front.
        // Straight down the line the mouse is pointing, which is the whole of
        // what "the crosshair is the aim" means once the eye is placed by the
        // same two angles. Screen centre is the look direction; the fighter
        // lands where the tilt puts them.
        let ahead = [along[0] * pitch.cos(), pitch.sin(), along[1] * pitch.cos()];
        Framing {
            eye,
            look_at: [
                eye[0] + ahead[0] * SIGHT,
                eye[1] + ahead[1] * SIGHT,
                eye[2] + ahead[2] * SIGHT,
            ],
            first_person: sky,
            hidden: crowding.max(covering),
            crowding,
        }
    }
}

fn lerp(from: f32, to: f32, at: f32) -> f32 {
    from + (to - from) * at
}

// ---------------------------------------------------------------------------
// Solving the framing
// ---------------------------------------------------------------------------

/// **How much of the arm stays in front of land too steep to walk up**: all of
/// it where the land behind rises no faster than a fighter could walk, so
/// nothing changes on a hillside (and the second number, nought to one, is how
/// far this has gone); and for land over that, in proportion, down
/// to as much as clears it with no lifting at all. Continuous in where the
/// fighter is and which way they look. On the map only: an arena fought on
/// alone keeps its rim's framing.
fn room_under_steep(
    focus: [f32; 3],
    feet: f32,
    offset: [f32; 3],
    arena: &sim::arena::Terrain,
) -> (f32, f32) {
    /// Samples along the arm.
    const STEPS: i32 = 12;
    /// Land this far over the steepest walk takes the arm all the way in, in
    /// metres; and a bump this high is nothing.
    const ALL_IN: f32 = 7.0;
    const BUMP: f32 = 0.5;
    if !arena.on_a_map() {
        return (1.0, 0.0);
    }
    let long = offset[0].hypot(offset[2]);
    let walk = crate::fx(sim::tuning::terrain_steepest());
    // How far the arm is over the land at `t` of it, with its clearance, and
    // how far the land there is over the steepest walk from the feet.
    let at = |t: f32| {
        let (x, z) = (focus[0] + offset[0] * t, focus[2] + offset[2] * t);
        let at = sim::V3::new(fx_of(x), fx_of(focus[1]), fx_of(z));
        let land = arena.relief_at(at).to_f32_for_render();
        let gap = focus[1] + offset[1] * t - land - FLOOR_CLEARANCE;
        (gap, land - feet - walk * long * t - BUMP)
    };
    let (mut over, mut met) = (0.0f32, None);
    for i in 1..=STEPS {
        let t = i as f32 / STEPS as f32;
        let (gap, by) = at(t);
        over = over.max(by);
        if gap < 0.0 && met.is_none() {
            met = Some(t);
        }
    }
    let (Some(mut far), true) = (met, over > 0.0) else {
        return (1.0, 0.0);
    };
    // Where it meets the land, closer than a sample.
    let mut free = far - 1.0 / STEPS as f32;
    for _ in 0..6 {
        let mid = (free + far) * 0.5;
        if at(mid).0 < 0.0 {
            far = mid;
        } else {
            free = mid;
        }
    }
    let walled = (over / ALL_IN).clamp(0.0, 1.0);
    (lerp(1.0, free, walled), walled)
}

/// How much of the camera's offset from the focus stays out of level geometry,
/// as a fraction between `MINIMUM` and one.
///
/// Marches the segment rather than solving it analytically: the arena is a
/// handful of boxes and this runs once a frame on the render side, where exact
/// determinism does not matter.
/// **How near a creature has to be for the arm to go through it**, metres
/// from its body to the fighter. A fighter at sword reach of a body five
/// metres long has it beside them or round them, and an arm that stopped at
/// its flank went to nothing, which put the eye on the fighter's back and the
/// screen full of plates. Farther than this the creature is level geometry as
/// ever; nearer, the camera keeps its place behind the fighter and the part of
/// the body between the eye and them is drawn away (`game::beast::place`).
pub const CLOSE: f32 = 6.0;

/// Does the camera's arm go through this creature, for a fighter whose middle
/// is at `fighter`? A species that says so (`FightDecl::camera_passes`), or any
/// creature close to them ([`CLOSE`]). The rig and the drawing both ask this,
/// so the arm is let through exactly where the part it runs through is
/// drawn away.
pub fn lets_the_arm_through(beast: &sim::Monster, fighter: [f32; 3]) -> bool {
    beast.sp().fight.camera_passes
        || beast.contains(
            sim::V3::new(fx_of(fighter[0]), fx_of(fighter[1]), fx_of(fighter[2])),
            fx_of(CLOSE),
        )
}

/// How far outside a solid the camera is held. Shared with the rule that says
/// a solid you are already inside cannot block you, so the two cannot disagree
/// about where "inside" starts.
const PADDING: f32 = 0.45;

fn unobstructed_fraction(
    focus: [f32; 3],
    offset: [f32; 3],
    beasts: &[Option<&sim::Monster>],
    arena: &sim::arena::Terrain,
    feet: f32,
) -> f32 {
    // **A low solid is ridden over, not walked into.** A stack no higher than
    // a fighter's head, beside him, took the arm in to a hand's width and put
    // the eye in his chest (the trial's second part: the Champion gone from the
    // screen, an empty yard in front of him). The arm that ends clear above it,
    // beyond it, passes it by: the fighter is seen over it, as over a fence.
    // Only if that end is itself in nothing; else the arm is as strict as ever.
    let top = feet + LOW_TOP;
    let strict = march(focus, offset, beasts, arena, None);
    if strict >= 1.0 {
        return strict;
    }
    let over = march(focus, offset, beasts, arena, Some(top));
    let end = [
        focus[0] + offset[0] * over,
        focus[1] + offset[1] * over,
        focus[2] + offset[2] * over,
    ];
    if over > strict && !inside_geometry(end, PADDING, arena, None) {
        over
    } else {
        strict
    }
}

/// How high a solid may stand and still be looked over rather than held off,
/// metres over the feet: under a fighter's head.
const LOW_TOP: f32 = 1.7;

fn march(
    focus: [f32; 3],
    offset: [f32; 3],
    beasts: &[Option<&sim::Monster>],
    arena: &sim::arena::Terrain,
    ignoring_under: Option<f32>,
) -> f32 {
    const STEPS: usize = 24;
    // Deliberately tiny. An arm that refuses to shorten past a comfortable
    // distance will happily hold the camera *inside* a wall when the fighter
    // stands close to one, which is far worse than going briefly first-person.
    // The cost is that the character can clip through the near plane when
    // backed against geometry; fading them out is the usual answer and is not
    // worth building yet.
    const MINIMUM: f32 = 0.04;
    for step in 1..=STEPS {
        let t = step as f32 / STEPS as f32;
        let p = [
            focus[0] + offset[0] * t,
            focus[1] + offset[1] * t,
            focus[2] + offset[2] * t,
        ];
        let blocked = inside_geometry(p, PADDING, arena, ignoring_under)
            || beasts.iter().flatten().any(|b| {
                b.contains(
                    sim::V3::new(fx_of(p[0]), fx_of(p[1]), fx_of(p[2])),
                    fx_of(PADDING),
                )
            });
        if blocked {
            return (t - 1.0 / STEPS as f32).max(MINIMUM);
        }
    }
    1.0
}

/// A brief close-up moves the eye between the ends of the rig's arm.
/// The arm can pass over a low wall while either endpoint is clear.
pub fn clear_eye(eye: [f32; 3], arena: &sim::arena::Terrain) -> bool {
    let at = sim::V3::new(fx_of(eye[0]), fx_of(eye[1]), fx_of(eye[2]));
    let pad = fx_of(PADDING);
    // All nearby solids matter here, even the low walls the normal arm
    // can look over and the trunks cut away along a player's sight line.
    eye[1] > crate::fx(arena.relief_at(at)) + FLOOR_CLEARANCE
        && !arena.around(at, pad).any(|s| {
            at.y > s.min.y.sub(pad)
                && at.y < s.max.y.add(pad)
                && s.covers_at(at.x, at.z, at.y.clamp(s.min.y, s.max.y), pad)
        })
}

fn inside_geometry(
    p: [f32; 3],
    pad: f32,
    arena: &sim::arena::Terrain,
    ignoring_under: Option<f32>,
) -> bool {
    // On a map, only the tiles round the point: the arm is a few metres long.
    let at = sim::V3::new(fx_of(p[0]), fx_of(p[1]), fx_of(p[2]));
    let pad = fx_of(pad);
    // Only what is large enough to hold the camera off: not a grown tree,
    // and not a platform, a post or a branch, which are cut away round the
    // line to the fighter instead (`Terrain::seen_around`).
    arena.seen_around(at, pad.add(sim::Fx::ONE)).any(|s| {
        if ignoring_under.is_some_and(|top| s.max.y.to_f32_for_render() <= top) {
            return false;
        }
        // **The solid's own shape, not its box.** A round one is a disc in
        // its box, and the box's corners are air: the Needle's dome is a
        // stack of rings ninety metres across, and a fighter on a ledge in
        // the corner of the top ring's box had the arm pulled to nothing
        // whenever it swung back over the dome (2026-10-20, from play).
        at.y.raw() > s.min.y.sub(pad).raw()
            && at.y.raw() < s.max.y.add(pad).raw()
            && s.covers_at(at.x, at.z, at.y.clamp(s.min.y, s.max.y), pad)
    })
}

/// Frame-rate independent smoothing. A raw `t` per frame converges at different
/// speeds depending on refresh rate, which makes the camera feel different on
/// different monitors for no reason the player can see.
fn smoothing_for(per_tick: f32, dt: f32) -> f32 {
    1.0 - (1.0 - per_tick).powf(dt * crate::TICK_HZ)
}

/// What else is in the arena this frame, and where the followed fighter's feet
/// are.
///
/// A struct rather than three arguments because the creature pair is one fact
/// -- there is an animal, and whether you are on it changes what it is to the
/// camera -- and a bare `bool` at a call site says nothing about which way
/// round it goes.
#[derive(Clone, Copy)]
pub struct Surroundings<'a> {
    /// Every creature slot: `World::monsters`. Empty in a fixture with none.
    pub beasts: &'a [Option<sim::Monster>],
    /// The fighter the camera is following is standing on a creature. None of
    /// them is then in the way: the one underfoot is not, and a second
    /// creature is the Pair, which nobody stands on.
    pub aboard: bool,
    /// How far the framing has swung over to the airborne one -- **the
    /// simulation's own number**, read out of the snapshot rather than worked
    /// out here. It has memory and it decides where abilities land, so it lives
    /// in `sim::state::Player::aloft`; the renderer only carries it across.
    ///
    /// Zero is the default, which is the grounded framing and is exactly what
    /// every fixture that never leaves the floor wants.
    pub aloft: f32,
    /// How high the fighter's feet are off the floor under them, as the camera
    /// may know it -- **the simulation's own number** too
    /// (`sim::state::Player::clear`), for the same reason as `aloft`: it moves
    /// the eye, so it moves the aim. Zero is the default, standing.
    pub clear: f32,
    /// What broken ground has done to the fighter's eye -- the simulation's
    /// too (`sim::state::Player::over`).
    pub over: sim::camera::Over,
    /// How far the ground has turned under the fighter since the match began,
    /// in radians -- `sim::state::Player::carry_yaw`, carried across by
    /// `view::interp`.
    ///
    /// **It is part of where they are looking, not part of where they are.**
    /// Stand on the creature and it walks a curve underneath you, and the
    /// simulation turns your whole frame of reference with it: the facing, the
    /// direction `W` walks, and the ray the crosshair draws are all built from
    /// the mouse *plus this*. So the camera is too, or the drawn fighter and
    /// the drawn crosshair end up describing two different people.
    ///
    /// It arrives beside the mouse rather than added into it because the two
    /// have different owners -- the mouse is the renderer's, this is the
    /// simulation's -- and a caller handed one number has no way to be told it
    /// forgot half of it. Zero is the default, which is the arena floor.
    pub carried: f32,
    /// The fighter is in a knockdown (`Player::impact_recovery` is not
    /// `None`): the arm opens out to keep the body in the frame
    /// ([`FLOORED_BACK`]). Off is the default.
    pub floored: bool,
    /// Where the fight is, as it stands: `World::terrain()`. Its solids are
    /// what the arm is pulled in from -- walls, a tower, a cave's vault
    /// overhead, and in the valley every place around this one. The default
    /// is the proving ground, which is every fixture's arena.
    pub arena: sim::arena::Terrain,
}

impl Default for Surroundings<'_> {
    fn default() -> Self {
        Surroundings {
            beasts: &[],
            aboard: false,
            aloft: 0.0,
            clear: 0.0,
            over: Default::default(),
            carried: 0.0,
            floored: false,
            arena: sim::arena::Terrain::bare(&sim::arena::proving_ground::ARENA),
        }
    }
}

/// RENDER-ONLY. Metres to the simulation's fixed point, for asking the
/// creature about a position the renderer computed. Nothing here feeds back
/// into a simulation -- the camera is not in the snapshot.
fn fx_of(v: f32) -> sim::Fx {
    sim::Fx::from_raw((v * crate::FX) as i32)
}
