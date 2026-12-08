//! What the fighter can see and hear, and what counts as an event.
//!
//! The screen is the simulation's own (`aim::in_view`: a cone round the look
//! from the camera's eye, then `sight_clear` from the chest, so nothing
//! behind the camera and nothing behind a rock is listed). What is heard is
//! the sound crate's cue table, read the way the game plays it.

use sim::aim;
use sim::critter::is as cs;
use sim::fixed::Fx;
use sim::math::{atan2_turns, wrap_turns};
use sim::monster::Doing;
use sim::state::{Action, MAX_PLAYERS};
use sim::{Input, V3, World};

use crate::{Ev, Kind, MEMORY, Session, bearing_text, flat_gap, m};

/// Something that can be pointed at, by the label an observation prints.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ent {
    /// A creature (`m0`).
    Monster(usize),
    /// One of a pack (`c3`).
    Critter(usize),
    /// A fighter nobody plays: a hall's dummy (`d1`).
    Fighter(usize),
}

impl Ent {
    pub fn label(self) -> String {
        match self {
            Ent::Monster(i) => format!("m{i}"),
            Ent::Critter(i) => format!("c{i}"),
            Ent::Fighter(i) => format!("d{i}"),
        }
    }

    pub fn parse(s: &str) -> Option<Ent> {
        let n: usize = s.get(1..)?.parse().ok()?;
        match s.as_bytes().first()? {
            b'm' => Some(Ent::Monster(n)),
            b'c' => Some(Ent::Critter(n)),
            b'd' => Some(Ent::Fighter(n)),
            _ => None,
        }
    }
}

/// One body, as the agent is told of it.
#[derive(Clone, Debug)]
pub struct View {
    pub ent: Ent,
    pub name: String,
    /// Its feet.
    pub pos: V3,
    /// Where the crosshair goes to be on it.
    pub point: V3,
    /// Metres along the floor.
    pub gap: f32,
    /// Degrees off the look, right positive.
    pub bearing: f32,
    pub hp: i32,
    pub doing: String,
    /// A damaging wind-up begun: frames left and frames in all.
    pub windup: Option<(u16, u16)>,
    pub leader: bool,
    /// On the screen and not behind anything.
    pub seen: bool,
    /// A record in the Meadow, not a body in the world: its hp is a whole percent.
    pub far: bool,
}

/// Whose small bodies the world holds, if it holds any.
fn w_critters_species(w: &sim::World) -> Option<sim::species::SpeciesId> {
    w.critters.any().then_some(w.critters.species)
}

fn lower(s: &str) -> String {
    s.to_lowercase()
}

impl Session {
    pub(crate) fn aim_turns(&self) -> Fx {
        Fx::from_raw(self.aim as i32)
    }

    fn off_look(&self, to: V3) -> f32 {
        let want = atan2_turns(to.z, to.x);
        m(wrap_turns(want.sub(self.aim_turns()))) * 360.0
    }

    /// Every body in the fight that can be hurt, nearest first, with whether
    /// it is on the screen.
    pub(crate) fn bodies(&self) -> Vec<View> {
        let w = &self.w;
        let me = &w.players[0];
        let chest = aim::origin(me.pos);
        let mut out = Vec::new();
        let mut push = |ent: Ent,
                        name: String,
                        pos: V3,
                        point: V3,
                        hp: i32,
                        doing: String,
                        windup: Option<(u16, u16)>,
                        leader: bool,
                        far: bool| {
            let to = point.sub(me.pos);
            let gap = flat_gap(point, me.pos);
            out.push(View {
                ent,
                name,
                pos,
                point,
                gap,
                bearing: self.off_look(to),
                hp,
                doing,
                windup,
                leader,
                seen: false,
                far,
            });
        };
        for (i, mon) in w.monsters.iter().enumerate() {
            let Some(mon) = mon.filter(|x| x.alive()) else {
                continue;
            };
            let sp = mon.sp();
            let (doing, windup) = match mon.doing {
                // What the screen shows it doing, where its life has words for
                // it (the Brackenmaw's stalk, rush and feed): the pose and the
                // pace, never the intent behind them.
                Doing::Prowl => (
                    sim::species::brackenmaw::looks(&mon)
                        .unwrap_or("prowl")
                        .to_string(),
                    None,
                ),
                Doing::Startup { kind, left } => {
                    let a = sp.attack(kind);
                    (
                        format!("WINDUP {} {}/{}f", lower(a.name), left, a.startup),
                        (a.damage > 0).then_some((left, a.startup)),
                    )
                }
                Doing::Active { kind, .. } => {
                    (format!("STRIKING {}", lower(sp.attack(kind).name)), None)
                }
                Doing::Recovery { kind, left } => (
                    format!(
                        "recovering {} {}f (open)",
                        lower(sp.attack(kind).name),
                        left
                    ),
                    None,
                ),
                Doing::Flinch { .. } => ("flinch (open)".to_string(), None),
                Doing::Stumble { .. } => ("STUMBLED (open)".to_string(), None),
                Doing::Toppled { .. } => ("TOPPLED (open!)".to_string(), None),
                other => (format!("{other:?}").to_lowercase(), None),
            };
            let point = mon.nearest_to(chest);
            push(
                Ent::Monster(i),
                lower(sp.name),
                mon.pos,
                point,
                mon.health,
                doing,
                windup,
                false,
                false,
            );
        }
        let sp = w.critters.sp();
        for (i, c) in w.critters.iter().enumerate() {
            if !c.alive() {
                continue;
            }
            let (doing, windup) = match c.state {
                cs::STARTUP => {
                    let a = sp.attack(c.act);
                    (
                        format!("WINDUP {} {}f", lower(a.name), c.timer),
                        (a.damage > 0).then_some((c.timer, a.startup)),
                    )
                }
                cs::ACTIVE => (format!("STRIKING {}", lower(sp.attack(c.act).name)), None),
                cs::RECOVERY => (format!("recovering {}f (open)", c.timer), None),
                cs::FLINCH => ("flinch".to_string(), None),
                // The Lakestilts' life is a head and a run: say only what the
                // screen shows (a head up or down, a herd running), never the
                // mood behind it. Printed only for bodies already seen.
                _ if sp.id == sim::species::SpeciesId::LAKESTILTS => {
                    let running = w.pack.is_some_and(|p| {
                        sim::species::lakestilts::mood(&p)
                            == sim::species::lakestilts::Mood::Bolting
                    });
                    // Back at a fallen one, a head down beside the body is
                    // low over it: the one thing the herd does that is not
                    // drinking.
                    let over = w
                        .pack
                        .and_then(|p| sim::species::lakestilts::mourning_at(&p))
                        .is_some_and(|at| {
                            sim::species::lakestilts::head_is_down(c)
                                && c.pos.sub(at).flat_len().raw() <= Fx::from_int(9).raw()
                        });
                    let text = if running {
                        "running"
                    } else if over {
                        "head-low-over-the-fallen"
                    } else if sim::species::lakestilts::head_is_down(c) {
                        "head-down"
                    } else {
                        "head-up"
                    };
                    (text.to_string(), None)
                }
                _ => ("prowl".to_string(), None),
            };
            let leader = c.has(sim::critter::flag::LEADER);
            let name = if leader {
                "LEADER".to_string()
            } else {
                lower(sp.name).trim_end_matches('s').to_string()
            };
            push(
                Ent::Critter(eye::id_of_critter(w, self.meadow(), i)),
                name,
                c.pos,
                c.body(sp).middle(),
                c.health as i32,
                doing,
                windup,
                leader,
                false,
            );
        }
        // **The Meadow's herds**: the records the renderer draws (`eye::distant`
        // reads them as `game::sighted` does), listed under the id they keep
        // when they come into the world. What a record shows of what it is
        // doing is its step: walking or standing.
        for d in eye::distant(w, self.meadow()) {
            let sp = d.species.get();
            let c = &d.critter;
            let point = c.body(sp).middle();
            let name = lower(sp.name).trim_end_matches('s').to_string();
            let step = if d.moving { "walking" } else { "standing" };
            let mood = match d.mood {
                sim::meadow::mood::ALERT => ", alert",
                sim::meadow::mood::FLEEING => ", fleeing",
                _ => "",
            };
            let doing = format!("far ({step}{mood})");
            push(
                Ent::Critter(d.id as usize),
                name,
                c.pos,
                point,
                i32::from(d.hp),
                doing,
                None,
                false,
                true,
            );
        }
        for i in 1..MAX_PLAYERS {
            if w.is_dummy(i) && w.players[i].health > 0 {
                let p = &w.players[i];
                push(
                    Ent::Fighter(i),
                    "dummy".to_string(),
                    p.pos,
                    p.pos.add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)),
                    p.health,
                    action_text(p),
                    None,
                    false,
                    false,
                );
            }
        }
        out.sort_by(|a, b| a.gap.total_cmp(&b.gap));
        out
    }

    /// [`Session::bodies`], each asked whether the camera shows it.
    pub(crate) fn views(&self) -> Vec<View> {
        let mut v = self.bodies();
        let w = &self.w;
        let stones = sim::stones::gather(&w.players);
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            arena: &ground,
        };
        let look = Input::looking_at(0, self.aim, self.pitch);
        for x in v.iter_mut() {
            x.seen = aim::in_view(0, look, x.point, sim::tuning::SCREEN_HALF_VIEW, &scene);
        }
        v
    }

    /// Is this point on the screen now, and not behind anything?
    pub(crate) fn visible(&self, point: V3) -> bool {
        let w = &self.w;
        let stones = sim::stones::gather(&w.players);
        let ground = w.terrain();
        let scene = aim::Scene {
            stones: &stones,
            players: &w.players,
            effects: &w.effects,
            quarry: &w.monsters,
            critters: &w.critters,
            arena: &ground,
        };
        let look = Input::looking_at(0, self.aim, self.pitch);
        aim::in_view(0, look, point, sim::tuning::SCREEN_HALF_VIEW, &scene)
    }

    /// What the agent remembers of a body it has seen: where it was last
    /// seen, if that was within [`MEMORY`] frames. The view is the stale one:
    /// the place, not the body as it is now.
    fn remembered(&self, real: &View) -> Option<View> {
        let (_, at, point) = *self.last_seen.iter().find(|(e, _, _)| *e == real.ent)?;
        if self.w.frame.saturating_sub(at) > MEMORY {
            return None;
        }
        let me = self.w.players[0].pos;
        let to = point.sub(me);
        let gap = flat_gap(point, me);
        Some(View {
            ent: real.ent,
            name: real.name.clone(),
            pos: point,
            point,
            gap,
            bearing: self.off_look(to),
            hp: 0,
            doing: "(last seen)".to_string(),
            windup: None,
            leader: real.leader,
            seen: false,
            far: real.far,
        })
    }

    /// **A body the agent may point at**: on the screen now, or remembered
    /// from when it was (at the place it was last seen). `None` for the
    /// nearest body means the nearest of those. Never a body nobody saw.
    pub(crate) fn locate(&self, ent: Option<Ent>) -> Option<View> {
        let bodies = self.bodies();
        match ent {
            Some(e) => {
                let v = bodies.into_iter().find(|v| v.ent == e)?;
                if self.visible(v.point) {
                    Some(v)
                } else {
                    self.remembered(&v)
                }
            }
            None => {
                if let Some(v) = bodies.iter().find(|v| self.visible(v.point)) {
                    return Some(v.clone());
                }
                bodies
                    .iter()
                    .filter_map(|v| self.remembered(v))
                    .min_by(|a, b| a.gap.total_cmp(&b.gap))
            }
        }
    }

    /// [`Session::locate`] by what the agent typed: a label, or `near`.
    pub(crate) fn resolve(&self, name: &str) -> Option<View> {
        if name == "near" {
            return self.locate(None);
        }
        self.locate(Some(Ent::parse(name)?))
    }

    // ------------------------------------------------------------------
    // The observation
    // ------------------------------------------------------------------

    pub(crate) fn observe(&mut self) -> String {
        let w = &self.w;
        let me = w.players[0];
        let mut out = format!(
            "t={} {} hp{}/{} {} {} @{:.1},{:.1} y{:.1} look {:.0}/{:.0}",
            w.frame,
            lower(me.class.name()),
            me.health,
            me.full_health(),
            action_text(&me),
            if me.grounded { "ground" } else { "air" },
            m(me.pos.x),
            m(me.pos.z),
            m(me.pos.y),
            deg(self.aim as f32),
            self.pitch as f32 * 360.0 / 65536.0,
        );
        let views = self.views();
        let mut shown = 0;
        let mut hidden = 0;
        for v in &views {
            if !v.seen {
                hidden += 1;
                continue;
            }
            if shown >= 8 {
                continue;
            }
            shown += 1;
            let max = self
                .max_hp
                .iter()
                .find(|(e, _)| *e == v.ent)
                .map(|(_, h)| *h);
            if v.far {
                out.push_str(&format!(
                    "\n{} {} d{:.1} {} hp{}% {}",
                    v.ent.label(),
                    v.name,
                    v.gap,
                    bearing_text(v.bearing),
                    v.hp,
                    v.doing
                ));
                continue;
            }
            out.push_str(&format!(
                "\n{} {} d{:.1} {} hp{}{} {}",
                v.ent.label(),
                v.name,
                v.gap,
                bearing_text(v.bearing),
                v.hp,
                max.map_or(String::new(), |h| format!("/{h}")),
                v.doing
            ));
        }
        // **A body that has fallen stays where it fell**, lying, for long enough
        // to be told from one that has gone: said for the Lakestilts, which are
        // what a walker comes to a lake to look at. It is not a thing that can
        // be pointed at, so it has a line and no label to aim by.
        let sp = w_critters_species(&self.w);
        let mut fallen = String::new();
        for (i, c) in self.w.critters.iter().enumerate() {
            if sp != Some(sim::species::SpeciesId::LAKESTILTS)
                || c.state != cs::DEAD
                || c.timer == 0
            {
                continue;
            }
            let at = c.body(self.w.critters.sp()).middle();
            if !self.visible(at) {
                continue;
            }
            let to = at.sub(self.w.players[0].pos);
            fallen.push_str(&format!(
                "\nc{i} {} d{:.1} {} LYING DEAD",
                if c.kind == 0 { "adult" } else { "young" },
                m(V3::new(to.x, Fx::ZERO, to.z).flat_len()),
                bearing_text(self.off_look(to)),
            ));
        }
        if shown == 0 && fallen.is_empty() {
            out.push_str("\nview: nothing");
        }
        out.push_str(&fallen);
        if hidden > 0 && shown > 0 {
            // No count: the agent only knows what it has seen or heard.
        }
        // Remember what was on screen, for "new".
        for v in views.iter().filter(|v| v.seen) {
            self.mark_seen(v.ent, v.point);
        }
        out.push_str(&self.sounds());
        out.push_str(&self.ground_text());
        out.push_str(&self.hall_text());
        out
    }

    pub(crate) fn mark_seen(&mut self, ent: Ent, point: V3) {
        let now = self.w.frame;
        match self.last_seen.iter_mut().find(|(e, _, _)| *e == ent) {
            Some(s) => {
                s.1 = now;
                s.2 = point;
            }
            None => self.last_seen.push((ent, now, point)),
        }
    }

    /// What was heard since the last look, nearest and loudest first.
    fn sounds(&mut self) -> String {
        let me = self.w.players[0].pos;
        let (mx, mz) = (m(me.x), m(me.z));
        let mut lines: Vec<(String, f32, f32, u32)> = Vec::new();
        for h in &self.heard {
            let (dx, dz) = (h.at[0] - mx, h.at[2] - mz);
            let d = (dx * dx + dz * dz).sqrt();
            if d > 60.0 {
                continue;
            }
            let name: String = h.name.split(' ').take(2).collect::<Vec<_>>().join(" ");
            // Footfalls only when near.
            if name.starts_with("step") && d > 12.0 {
                continue;
            }
            let ang = (dz.atan2(dx) / std::f32::consts::TAU * 360.0)
                - (self.aim as f32 * 360.0 / 65536.0);
            let mut ang = ang % 360.0;
            if ang > 180.0 {
                ang -= 360.0;
            }
            if ang < -180.0 {
                ang += 360.0;
            }
            match lines.iter_mut().find(|l| l.0 == name) {
                Some(l) => {
                    l.3 += 1;
                    if d < l.1 {
                        l.1 = d;
                        l.2 = ang;
                    }
                }
                None => lines.push((name, d, ang, 1)),
            }
            let _ = h.frame;
        }
        self.heard.clear();
        if lines.is_empty() {
            return String::new();
        }
        lines.sort_by(|a, b| a.1.total_cmp(&b.1));
        let parts: Vec<String> = lines
            .iter()
            .take(6)
            .map(|(n, d, a, c)| {
                format!(
                    "{n} d{d:.0} {}{}",
                    bearing_text(*a),
                    if *c > 1 {
                        format!(" x{c}")
                    } else {
                        String::new()
                    }
                )
            })
            .collect();
        format!("\nsnd: {}", parts.join(" | "))
    }

    /// Solid ground round the fighter, relative to the look: what is solid
    /// (`f9`: nine metres to a wall), and where the ground ahead changes, in
    /// words a player reads off the screen: `ledge 9m` (a drop with nothing
    /// to stand on beyond it at this height), `gap 4m` (a drop with the same
    /// level on its far side, so a bridge is a bridge and a gap a gap),
    /// `climb 2m` (the ground steps up), each with how far off it begins.
    fn ground_text(&self) -> String {
        let w = &self.w;
        let me = &w.players[0];
        let ground = w.terrain();
        // Only the directions inside the screen's width (about 90 degrees):
        // ahead and the two diagonals. Sides and behind are not on it.
        let names = ["f", "fr", "r", "br", "b", "bl", "l", "fl"];
        let on_screen = |k: usize| matches!(k, 0 | 1 | 7);
        let reach = Fx::from_int(12);
        let from = aim::origin(me.pos);
        let mut walls = Vec::new();
        let mut edges = Vec::new();
        for (k, name) in names.iter().enumerate().filter(|(k, _)| on_screen(*k)) {
            let turn = Fx::from_raw((self.aim as i32).wrapping_add(k as i32 * 8192));
            let dir = V3::from_turns(turn);
            let room = aim::room_along(from, dir, reach, &ground);
            if room.raw() < reach.raw() {
                walls.push(format!("{name}{:.0}", m(room)));
            }
            if let Some(change) = self.ground_ahead(&ground, dir) {
                edges.push(format!("{name} {change}"));
            }
        }
        let mut parts = Vec::new();
        if !walls.is_empty() {
            parts.push(walls.join(" "));
        }
        if !edges.is_empty() {
            parts.push(edges.join(", "));
        }
        if parts.is_empty() {
            return String::new();
        }
        format!("\nwall: {}", parts.join(" | "))
    }

    /// The first change of the ground along `dir` within sixteen metres, as
    /// words, or nothing if it stays level (a slope is not a change).
    fn ground_ahead(&self, ground: &sim::arena::Terrain, dir: V3) -> Option<String> {
        let me = &self.w.players[0];
        let y0 = me.pos.y;
        let probe = |d: f32| {
            let p = me.pos.add(dir.scale(Fx::ratio((d * 100.0) as i32, 100)));
            m(ground
                .ground_under(V3::new(p.x, y0.add(Fx::ratio(1, 10)), p.z))
                .sub(y0))
        };
        let mut last = 0.0f32;
        let mut d = 0.5f32;
        while d <= 16.0 {
            let h = probe(d);
            if h - last > 0.7 && h > 0.7 {
                return Some(format!("climb {:.0}m in {:.0}m", h.max(1.0).round(), d));
            }
            if h < -1.0 && last - h > 0.7 {
                // A drop. Is there the same level again within sixteen metres
                // of the edge? Then it is a gap, and its width is the void.
                let mut e = d + 0.5;
                while e <= d + 14.0 && e <= 30.0 {
                    if probe(e) >= -1.5 {
                        return Some(format!("gap {:.0}m in {:.0}m", e - d, d));
                    }
                    e += 0.5;
                }
                return Some(format!("ledge {:.0}m in {:.0}m", -probe(d + 0.5), d));
            }
            last = h;
            d += 0.5;
        }
        None
    }

    fn hall_text(&self) -> String {
        let w = &self.w;
        let Some(t) = sim::tutorial::of(w.arena) else {
            return String::new();
        };
        let local = w.players[0].pos;
        let room = sim::tutorial::room_at(t, local.x);
        let r = &t.rooms[room];
        let (_, hi) = sim::tutorial::span(room);
        let mut todo = Vec::new();
        let mut done = 0;
        for (k, task) in r.tasks.iter().enumerate() {
            if self.progress.times(t.class, room, k) > 0 {
                done += 1;
            } else {
                todo.push(format!("{} [{}]", task.what, task.keys));
            }
        }
        format!(
            "\nhall room {}/{} \"{}\"{} x{:.0} (next room at x{:.0}) tasks {}/{}{}",
            room + 1,
            t.rooms.len(),
            r.title,
            if r.advanced { " (adv)" } else { "" },
            m(local.x),
            m(hi),
            done,
            r.tasks.len(),
            if todo.is_empty() {
                String::new()
            } else {
                format!(" todo: {}", todo.join("; "))
            }
        )
    }

    pub(crate) fn tasks(&self) -> String {
        let w = &self.w;
        let Some(t) = sim::tutorial::of(w.arena) else {
            return "not in a hall".to_string();
        };
        let local = w.players[0].pos;
        let room = sim::tutorial::room_at(t, local.x);
        let r = &t.rooms[room];
        let mut out = format!(
            "room {}/{} {}\n{}\n",
            room + 1,
            t.rooms.len(),
            r.title,
            r.intro
        );
        if room == 0 {
            out.push_str(&format!("{}\n{}\n{}\n", t.what, t.plays, t.wins));
        }
        for (k, task) in r.tasks.iter().enumerate() {
            out.push_str(&format!(
                "[{}] {} -- {} (x{})\n",
                if self.progress.times(t.class, room, k) > 0 {
                    "x"
                } else {
                    " "
                },
                task.what,
                task.keys,
                self.progress.times(t.class, room, k)
            ));
        }
        let (d, of) = self.progress.rooms_done(t, false);
        out.push_str(&format!("basic rooms done {d}/{of}"));
        out
    }

    // ------------------------------------------------------------------
    // Events
    // ------------------------------------------------------------------

    /// **What a blow taken sounded like**, as a player would know it: how
    /// much, from where (a bearing off the look, `underfoot` for the ground
    /// coming up), and the sound of it -- never a name or an id, because the
    /// screen may not show the thing. A fall is `underfoot`: the landing's own
    /// footfall is what the speakers play.
    fn hit_text(
        &self,
        was: &sim::state::Player,
        now: &sim::state::Player,
        cues: &sound::cue::Cues,
    ) -> String {
        let lost = was.health - now.health;
        let (mx, mz) = (m(now.pos.x), m(now.pos.z));
        let at = |c: &sound::cue::Cue| (c.at[0] - mx).hypot(c.at[2] - mz);
        let bearing = |c: &sound::cue::Cue| {
            let ang = ((c.at[2] - mz).atan2(c.at[0] - mx) / std::f32::consts::TAU * 360.0)
                - (self.aim as f32 * 360.0 / 65536.0);
            bearing_text((ang + 540.0).rem_euclid(360.0) - 180.0)
        };
        let short = |c: &sound::cue::Cue| {
            c.patch
                .name()
                .split(' ')
                .take(2)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let landed = !was.grounded && now.grounded;
        // The thing's own sound, away from the fighter, if there is one.
        let away = cues
            .iter()
            .filter(|c| at(c) > 1.5 && at(c) < 40.0)
            .min_by(|a, b| at(a).total_cmp(&at(b)));
        // The sound at the fighter: a blow's strike, or a landing's step.
        let here = cues.iter().filter(|c| at(c) <= 1.5).find(|c| {
            let n = c.patch.name();
            n.starts_with("strike") || n.starts_with("step")
        });
        let hp = now.health;
        if landed && away.is_none() {
            let what = here.map_or("a landing".to_string(), short);
            return format!("-{lost} from underfoot, a hard landing ({what}) hp{hp}");
        }
        match (away, here) {
            (Some(c), h) => format!(
                "-{lost} from {} {}{} hp{hp}",
                bearing(c),
                short(c),
                h.map_or(String::new(), |h| format!(", struck {}", short(h))),
            ),
            (None, Some(h)) => format!("-{lost} from nowhere you can place, {} hp{hp}", short(h)),
            (None, None) => format!("-{lost} from nowhere you can place, silently hp{hp}"),
        }
    }

    /// What happened between `before` and the world as it stands.
    pub(crate) fn detect(&mut self, before: &World, cues: &sound::cue::Cues) -> Vec<Ev> {
        let mut evs = Vec::new();
        let at = self.ran;
        let after = &self.w;
        let (was, now) = (before.players[0], after.players[0]);
        if now.health < was.health {
            evs.push(Ev {
                kind: Kind::Hit,
                at,
                text: self.hit_text(&was, &now, cues),
            });
        }
        // **A fall the game undid**: dead on the ground, stood back up where
        // the fighter came in, in the same frame -- health back and a long
        // way off. Said as it is, since the screen only jumps.
        if now.health > was.health && flat_gap(now.pos, was.pos) > 8.0 {
            evs.push(Ev {
                kind: Kind::Fell,
                at,
                text: format!("-- put back at {:.1},{:.1}", m(now.pos.x), m(now.pos.z)),
            });
        }
        if now.health <= 0 && was.health > 0 {
            evs.push(Ev {
                kind: Kind::Dead,
                at,
                text: "you died".into(),
            });
        }
        let within = self.windup_within;
        let me = now.pos;
        // What is on the screen, asked once and only if something happens.
        let mut seen: Option<Vec<Ent>> = None;
        let mut on_screen = |s: &Session, e: Ent| {
            seen.get_or_insert_with(|| s.views().iter().filter(|v| v.seen).map(|v| v.ent).collect())
                .contains(&e)
        };
        // Off the screen a thing is only what a sound gives: the nearest cue
        // to where it is, with no id, name or move.
        let heard = |s: &Session, at: V3| -> Option<Ev> {
            let (ax, az) = (m(at.x), m(at.z));
            let c = cues
                .iter()
                .map(|c| (c, (c.at[0] - ax).hypot(c.at[2] - az)))
                .filter(|(_, d)| *d < 4.0)
                .min_by(|a, b| a.1.total_cmp(&b.1))?
                .0;
            let (dx, dz) = (
                c.at[0] - m(s.w.players[0].pos.x),
                c.at[2] - m(s.w.players[0].pos.z),
            );
            let d = dx.hypot(dz);
            let ang =
                (dz.atan2(dx) / std::f32::consts::TAU * 360.0) - (s.aim as f32 * 360.0 / 65536.0);
            let ang = (ang + 540.0).rem_euclid(360.0) - 180.0;
            let name: String = c
                .patch
                .name()
                .split(' ')
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            Some(Ev {
                kind: Kind::Heard,
                at: s.ran,
                text: format!("{name} d{d:.0} {}", bearing_text(ang)),
            })
        };
        let flat = |p: V3| flat_gap(p, me);
        for (i, (b, a)) in before
            .monsters
            .iter()
            .zip(after.monsters.iter())
            .enumerate()
        {
            let (Some(b), Some(a)) = (b, a) else {
                continue;
            };
            if b.alive() && !a.alive() && on_screen(self, Ent::Monster(i)) {
                evs.push(Ev {
                    kind: Kind::Kill,
                    at,
                    text: format!("m{i} {} dead", lower(a.sp().name)),
                });
            }
            if let Doing::Startup { kind, left } = a.doing {
                let fresh = !matches!(b.doing, Doing::Startup { kind: k, .. } if k == kind);
                let atk = a.sp().attack(kind);
                let d = flat(a.pos);
                if fresh && atk.damage > 0 && d <= within + 6.0 && !on_screen(self, Ent::Monster(i))
                {
                    evs.extend(heard(self, a.pos));
                } else if fresh && atk.damage > 0 && d <= within + 6.0 {
                    evs.push(Ev {
                        kind: Kind::Windup,
                        at,
                        text: format!(
                            "m{i} {} {} {}f d{:.0}",
                            lower(a.sp().name),
                            lower(atk.name),
                            left,
                            d
                        ),
                    });
                }
            }
        }
        let sp = after.critters.sp();
        for (i, (b, a)) in before
            .critters
            .iter()
            .zip(after.critters.iter())
            .enumerate()
        {
            let id = eye::id_of_critter(after, self.meadow(), i);
            if b.alive() && !a.alive() && a.state == cs::DEAD && on_screen(self, Ent::Critter(id)) {
                evs.push(Ev {
                    kind: Kind::Kill,
                    at,
                    text: format!("c{id} dead"),
                });
            }
            if a.alive() && a.state == cs::STARTUP && b.state != cs::STARTUP {
                let atk = sp.attack(a.act);
                let d = flat(a.pos);
                if atk.damage > 0 && d <= within && !on_screen(self, Ent::Critter(id)) {
                    evs.extend(heard(self, a.pos));
                } else if atk.damage > 0 && d <= within {
                    evs.push(Ev {
                        kind: Kind::Windup,
                        at,
                        text: format!("c{id} {} {}f d{:.0}", lower(atk.name), a.timer, d),
                    });
                }
            }
        }
        if let Some(word) = self.progress.observe(before, &self.w, 0) {
            let text = match word {
                sim::tutorial::Word::Done { room, task, times } => {
                    format!("done room{} task{} x{}", room + 1, task + 1, times)
                }
                sim::tutorial::Word::Missed { room, task } => {
                    format!("missed room{} task{} (did not land)", room + 1, task + 1)
                }
            };
            evs.push(Ev {
                kind: Kind::Task,
                at,
                text,
            });
        }
        // Something new on the screen: not seen for a second and a half.
        if self.w.frame % 3 == 0 {
            let frame = self.w.frame;
            let seen: Vec<(Ent, V3, bool)> = self
                .views()
                .iter()
                .filter(|v| v.seen)
                .map(|v| (v.ent, v.point, v.far))
                .collect();
            for (ent, point, far) in seen {
                // A far animal turning in and out of the screen as the look
                // swings is not news a second time: it wakes an intent once.
                let fresh = self
                    .last_seen
                    .iter()
                    .find(|(e, _, _)| *e == ent)
                    .is_none_or(|(_, f, _)| !far && frame.saturating_sub(*f) > 90);
                if fresh && let Some(v) = self.bodies().into_iter().find(|v| v.ent == ent) {
                    evs.push(Ev {
                        kind: Kind::New,
                        at,
                        text: format!(
                            "{} {} d{:.0} {}",
                            ent.label(),
                            v.name,
                            v.gap,
                            bearing_text(v.bearing)
                        ),
                    });
                }
                self.mark_seen(ent, point);
            }
        }
        evs
    }
}

/// What a fighter is doing, in a word or two.
pub(crate) fn action_text(p: &sim::state::Player) -> String {
    let name = |kind: u8| sim::moves::get(p.class, kind).name.to_lowercase();
    match p.action {
        Action::Free => "free".into(),
        Action::Startup { kind, left } => format!("{} windup {left}f", name(kind)),
        Action::Active { kind, .. } => format!("{} active", name(kind)),
        Action::Recovery { kind, left } => format!("{} recovery {left}f", name(kind)),
        Action::Guard { .. } => "guarding".into(),
        Action::BlockStun { left } => format!("blockstun {left}f"),
        Action::HitStun { left } => format!("HITSTUN {left}f"),
        Action::Stagger { left } => format!("STAGGER {left}f"),
        Action::Dodge { left } => format!("dodging {left}f"),
        Action::Held { left } => format!("HELD {left}f"),
        Action::Channel { kind, held } => format!("{} charging {held}f", name(kind)),
    }
}

/// A yaw in wire units as whole degrees, 0 to 359.
pub(crate) fn deg(raw: f32) -> f32 {
    (raw * 360.0 / 65536.0).round() % 360.0
}
