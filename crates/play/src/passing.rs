//! **On the way**: a long walk's reply ends with what was on the screen as it
//! went, in the order it came -- a player walking sees the whole way, and a
//! tester who is told only where a walk ended cannot tell a dull place from a
//! silent tool.
//!
//! Every half second the walk is *watched*, never steered: nothing here writes
//! to the World, the bot's memory or the hand, so the walk is the same walk
//! with it or without it. **Only what the walker's own look showed at that
//! moment is told** -- bodies and landmarks that `aim::in_view` passes, shapes
//! and bright things read off the eye's picture -- or what is underfoot, or
//! what was heard. No sweep of the view: the look is the one the walker had.
//!
//! Two or three pictures of the moments with the most new on the screen go on
//! the review strip (`shot <n>`), and the line for the rig's log
//! (`passed ...`, the side channel) says how long the longest stretch with
//! nothing in it was, and where.

use sim::arena::Material;
use sim::{Fx, V3};

use crate::observe::Ent;
use crate::seen::side_words;
use crate::strip::{Held, Snap};
use crate::{Session, flat_gap, m};

/// A walk shorter than this (frames) says nothing of the way.
pub(crate) const LONG: u32 = 8 * 60;
/// Frames between looks.
const EVERY: u32 = 60;
/// Frames between readings of the picture (shapes, bright things).
const PICTURE_EVERY: u32 = 120;
/// The picture read, pixels.
const PIC: (usize, usize) = (192, 108);
/// Shapes further off than this (metres) are not passed close.
const NEAR_SHAPE: f32 = 25.0;
/// A landmark this near (metres) keeps a stretch from being empty.
const NEAR_LANDMARK: f32 = 60.0;
/// A landmark never nearer than this was only ever in the distance.
const FAR_LANDMARK: f32 = 100.0;
/// A stretch with nothing in it this long (frames) is said.
const EMPTY: u32 = 12 * 60;
/// The ground rising or falling this much underfoot (metres) is a slope.
const SLOPE: f32 = 4.0;
/// Pictures kept along the way.
const PICTURES: usize = 3;
/// ... no two of them nearer in time than this (frames).
const APART: u32 = 8 * 60;

/// What a line is about.
enum What {
    /// Bodies of one name.
    Creature {
        name: String,
        ids: Vec<Ent>,
        doings: Vec<String>,
        /// Heads that came up while watched.
        raised: usize,
        down: Vec<Ent>,
    },
    /// A thing of the picture, at a place of the map.
    Shape {
        kind: u8,
        form: &'static str,
        at: [f32; 2],
        wide: f32,
    },
    Landmark {
        name: &'static str,
        foot: (i32, i32),
    },
    /// Told as it is: a change underfoot, a sound, something bright.
    Said(String),
    /// An edge with a drop past it, at a place of the map; the last time seen.
    Edge { words: String, at: [f32; 2] },
}

struct Item {
    what: What,
    /// Frames into the walk.
    first: u32,
    last: u32,
    side: String,
    /// How far off it was when it first came, metres.
    first_gap: f32,
    /// The nearest it got, metres, and when and which side.
    near: f32,
    near_at: u32,
    near_side: String,
}

struct Picture {
    score: u32,
    at: u32,
    frame: u32,
    snap: Box<Snap>,
}

/// A walk being watched.
pub(crate) struct Walk {
    items: Vec<Item>,
    /// Looks at which something near was there: frames into the walk.
    busy: Vec<u32>,
    pictures: Vec<Picture>,
    /// Where the walk was at each look (map metres) and what was underfoot.
    went: Vec<(u32, [f32; 2], &'static str)>,
    ground: Option<&'static str>,
    pending_ground: Option<(&'static str, u32)>,
    water: u8,
    pending_water: Option<(u8, u32)>,
    trodden: bool,
    pending_trodden: Option<(bool, u32)>,
    /// The height a climb or fall of the ground is measured from, and when.
    base: (f32, u32),
    peak: (f32, u32),
    heard_to: u32,
    /// Looks taken, and those where the look was along the way walked.
    pub(crate) looks: (u32, u32),
    last_pos: Option<V3>,
}

fn clock(f: u32) -> String {
    let s = f / 60;
    format!("{}:{:02}", s / 60, s % 60)
}

fn metres(v: f32) -> f32 {
    if v >= 100.0 {
        (v / 10.0).round() * 10.0
    } else {
        v.round().max(1.0)
    }
}

fn number(n: usize) -> String {
    [
        "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ]
    .get(n)
    .map_or_else(|| n.to_string(), |w| w.to_string())
}

fn ground_word(m: Material) -> &'static str {
    match m {
        Material::Ground => "bare earth",
        Material::Grass => "turf",
        Material::Rock => "bare rock",
        Material::Stone => "dressed stone",
        Material::Sand => "sand",
        Material::Snow => "snow",
        Material::Ash => "ash",
        Material::Peat => "marsh ground",
        Material::Water => "shallow water",
        Material::Wood => "timber",
        Material::Crystal => "crystal",
    }
}

/// So many of a name: `two six-legged creatures, each about 6 m`.
fn who(name: &str, seen: usize) -> String {
    let Some(one) = name.strip_prefix("a ") else {
        return match seen {
            1 => format!("a {name}"),
            n => format!("{} {name}s", number(n)),
        };
    };
    match (seen, one.split_once(", about ")) {
        (1, _) => name.to_string(),
        (n, Some((body, size))) => format!("{} {body}s, each about {size}", number(n)),
        (n, None) => format!("{} times over, {name}", number(n)),
    }
}

/// The screen's words for what a body is doing, without the frame counts.
fn doing_word(raw: &str) -> Option<String> {
    let raw = raw.split(", ").next().unwrap_or(raw);
    let far = raw.strip_prefix("far (").map(|r| r.trim_end_matches(')'));
    let word = match far.unwrap_or(raw) {
        "head-down" => "head down",
        "head-up" => "head up",
        "head-low-over-the-fallen" => "head low over the fallen one",
        "running" => "running",
        "walking" => "walking",
        "standing" => "standing",
        "scattering" => "scattering",
        "parting round you" => "parting round you",
        "under the ground" => "under the ground",
        "flinch" => "flinching",
        r if r.starts_with("WINDUP") || r.starts_with("STRIKING") => {
            let mut w = r.split_whitespace();
            let lead = if w.next() == Some("WINDUP") {
                "winding up"
            } else {
                "striking"
            };
            let name: Vec<&str> = w.take_while(|t| !t.ends_with('f')).collect();
            return Some(format!("{lead} {}", name.join(" ")));
        }
        "prowl" | "" => return None,
        r if r.starts_with("recovering") => return None,
        r => return Some(r.to_string()),
    };
    Some(word.to_string())
}

/// What a sound from off the walker's own body is, from its patch's name.
fn sound_word(name: &str) -> Option<String> {
    let mut w = name.split_whitespace();
    let first = w.next()?;
    Some(match first {
        "step" => format!("footfalls on {}", w.next().unwrap_or("the ground")),
        "growl" => "a growl".into(),
        "scraping" | "short" => "a snarl".into(),
        "rattling" => "plates rattling".into(),
        "creaking" => "plates creaking".into(),
        "double" => "a double clack".into(),
        "dry" => "a dry rasp".into(),
        "air" => "air rushing".into(),
        "breath" => "a breath out".into(),
        "windup" | "swing" => "something swinging".into(),
        "ring" => "a ringing".into(),
        "gust" => "a gust".into(),
        "scrape" => format!("something scraping on {}", w.next().unwrap_or("the ground")),
        "roar" => "a roar".into(),
        "shot" => "something shooting".into(),
        "flesh" | "hide" | "plate" | "shield" => "a blow landing".into(),
        "rumble" => "a rumble".into(),
        "crackle" => "crackling".into(),
        "wet" => match w.next() {
            Some("intake") => "a wet intake of breath".into(),
            Some("pop") => "a wet pop".into(),
            _ => "a wet sound".into(),
        },
        m @ ("stone" | "rock" | "earth" | "grass" | "sand" | "snow" | "ash" | "peat" | "water"
        | "wood") => format!("a knock on {m}"),
        _ => "a sound".into(),
    })
}

/// Connected pieces of the picture that stand near: (tag, form, map place,
/// metres off, width, pixel column).
fn shapes(img: &eye::Image, me: V3, origin: V3) -> Vec<(u8, &'static str, [f32; 2], f32, f32)> {
    use eye::words::{BODY, BUSH, FALLING, LAND, SELF, SKY, TREE};
    let d = &img.depth;
    let (w, h) = (img.w / 2, img.h / 2);
    let feet = m(me.y);
    let (mx, mz) = (m(me.x), m(me.z));
    // Every other pixel: (tag, world point, flat metres off).
    let cells: Vec<(u8, [f32; 3], f32)> = (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) * 2, (i / w) * 2);
            let Some((p, tag)) = d.point_at(img.w, img.h, x, y) else {
                return (SKY, [0.0; 3], 0.0);
            };
            let gap = (p[0] - mx).hypot(p[2] - mz);
            let plain = matches!(tag, SKY | LAND | BODY | SELF);
            // A top at the feet is footing, not a thing passed.
            let tall = matches!(tag, TREE | BUSH | FALLING) || p[1] - feet > 1.0;
            if plain || !tall || gap > NEAR_SHAPE {
                (SKY, p, gap)
            } else {
                (tag, p, gap)
            }
        })
        .collect();
    let mut done = vec![false; w * h];
    let mut out = Vec::new();
    for s in 0..w * h {
        let tag = cells[s].0;
        if tag == SKY || done[s] {
            continue;
        }
        done[s] = true;
        let mut stack = vec![s];
        let (mut n, mut near, mut sx, mut sz) = (0usize, f32::MAX, 0.0, 0.0);
        let (mut x0, mut x1, mut y0, mut y1) = (w, 0, h, 0);
        while let Some(c) = stack.pop() {
            let (x, y) = (c % w, c / w);
            let (_, p, gap) = cells[c];
            n += 1;
            near = near.min(gap);
            sx += p[0];
            sz += p[2];
            (x0, x1, y0, y1) = (x0.min(x), x1.max(x + 1), y0.min(y), y1.max(y + 1));
            let next = [
                (x > 0).then(|| c - 1),
                (x + 1 < w).then(|| c + 1),
                (y > 0).then(|| c - w),
                (y + 1 < h).then(|| c + w),
            ];
            for q in next.into_iter().flatten() {
                if !done[q] && cells[q].0 == tag && (cells[q].2 - gap).abs() < 0.3 * gap.max(3.0) {
                    done[q] = true;
                    stack.push(q);
                }
            }
        }
        // A sliver is not a thing.
        if n < 20 {
            continue;
        }
        let per = near.max(1.0) / (d.focal * 0.5);
        let (wide, high) = ((x1 - x0) as f32 * per, (y1 - y0) as f32 * per);
        let form = match tag {
            TREE if wide > 1.6 * high => "a stand of trees",
            TREE => "a tree",
            BUSH => "bushes",
            FALLING => "water streaming down",
            _ if high > 2.2 * wide => "a tall narrow shape",
            _ if wide > 2.2 * high => "a long low mass",
            _ => "a broad mass",
        };
        let at = [sx / n as f32 + m(origin.x), sz / n as f32 + m(origin.z)];
        out.push((tag, form, at, near, wide));
    }
    out
}

impl Walk {
    pub(crate) fn new(s: &Session) -> Walk {
        let y = m(s.w.players[0].pos.y.add(s.w.map_origin().y));
        Walk {
            items: Vec::new(),
            busy: Vec::new(),
            pictures: Vec::new(),
            went: Vec::new(),
            ground: None,
            pending_ground: None,
            water: 0,
            pending_water: None,
            trodden: false,
            pending_trodden: None,
            base: (y, 0),
            peak: (y, 0),
            heard_to: s.w.frame,
            looks: (0, 0),
            last_pos: None,
        }
    }

    fn say(&mut self, at: u32, words: String) {
        if !self
            .items
            .iter()
            .any(|i| matches!(&i.what, What::Said(w) if *w == words))
        {
            self.items.push(Item {
                what: What::Said(words),
                first: at,
                last: at,
                side: String::new(),
                first_gap: 0.0,
                near: 0.0,
                near_at: at,
                near_side: String::new(),
            });
        }
    }

    /// Look, if it is time to: `ran` frames into the walk.
    pub(crate) fn watch(&mut self, s: &Session, ran: u32) {
        if ran % EVERY != 0 {
            return;
        }
        let before = self.items.len();
        let mut score = 0;
        let w = &s.w;
        let me = w.players[0];
        let o = w.map_origin();
        let at = me.pos.add(o);
        let ground = w.terrain();
        let mut busy = false;

        // Where the walker was a look ago: its own noises trail from there.
        let was = self.last_pos.unwrap_or(at);
        // How much of the way was looked along.
        if let Some(last) = self.last_pos
            && flat_gap(at, last) > 0.5
        {
            self.looks.0 += 1;
            if s.off_look(at.sub(last)).abs() < 15.0 {
                self.looks.1 += 1;
            }
        }
        self.last_pos = Some(at);

        // Bodies.
        let views = s.views();
        let mut names: Vec<&str> = Vec::new();
        for v in views.iter().filter(|v| v.seen) {
            if !names.contains(&v.name.as_str()) {
                names.push(&v.name);
            }
        }
        for name in names {
            let group: Vec<_> = views.iter().filter(|v| v.seen && v.name == name).collect();
            // `views` is nearest first.
            let near = group[0];
            busy |= near.gap <= NEAR_LANDMARK;
            let i = self
                .items
                .iter()
                .position(|i| matches!(&i.what, What::Creature { name: n, .. } if n == name));
            let i = i.unwrap_or_else(|| {
                score += 3;
                self.items.push(Item {
                    what: What::Creature {
                        name: name.to_string(),
                        ids: Vec::new(),
                        doings: Vec::new(),
                        raised: 0,
                        down: Vec::new(),
                    },
                    first: ran,
                    last: ran,
                    side: side_words(near.bearing),
                    first_gap: near.gap,
                    near: near.gap,
                    near_at: ran,
                    near_side: side_words(near.bearing),
                });
                self.items.len() - 1
            });
            let item = &mut self.items[i];
            item.last = ran;
            if near.gap < item.near {
                (item.near, item.near_at) = (near.gap, ran);
                item.near_side = side_words(near.bearing);
            }
            if let What::Creature {
                ids,
                doings,
                raised,
                down,
                ..
            } = &mut item.what
            {
                for v in &group {
                    if !ids.contains(&v.ent) {
                        ids.push(v.ent);
                    }
                    if v.doing == "head-down" {
                        if !down.contains(&v.ent) {
                            down.push(v.ent);
                        }
                    } else if v.doing == "head-up" && down.contains(&v.ent) {
                        down.retain(|e| *e != v.ent);
                        *raised += 1;
                    }
                    let word = doing_word(&v.doing).map(|d| match d.split_once(' ') {
                        // `--sight screen` names no move.
                        Some(("winding", _)) if s.screen_on() => "winding up".to_string(),
                        Some(("striking", _)) if s.screen_on() => "striking".to_string(),
                        _ => d,
                    });
                    if let Some(d) = word
                        && !doings.contains(&d)
                        && doings.len() < 3
                    {
                        doings.push(d);
                    }
                }
            }
        }

        // Landmarks.
        for (gap, off, lm) in s.landmarks_on_screen() {
            busy |= gap <= NEAR_LANDMARK;
            let key = (lm.foot[0] as i32, lm.foot[2] as i32);
            let found = self.items.iter_mut().find(|i| {
                matches!(&i.what, What::Landmark { name, foot } if *name == lm.name && *foot == key)
            });
            match found {
                Some(item) => {
                    item.last = ran;
                    if gap < item.near {
                        (item.near, item.near_at) = (gap, ran);
                        item.near_side = side_words(off);
                    }
                }
                None => {
                    score += 2;
                    self.items.push(Item {
                        what: What::Landmark {
                            name: lm.name,
                            foot: key,
                        },
                        first: ran,
                        last: ran,
                        side: side_words(off),
                        first_gap: gap,
                        near: gap,
                        near_at: ran,
                        near_side: side_words(off),
                    });
                }
            }
        }

        // The picture: shapes near, and bright things.
        if ran % PICTURE_EVERY == 0 {
            let mut opts = eye::Options::new(PIC.0, PIC.1);
            opts.look = Some(eye::Look {
                aim: s.aim,
                pitch: s.pitch,
            });
            opts.names = false;
            opts.overlay = false;
            opts.range = 40.0;
            // Depth and tags only (a third of the cost), unless something in
            // view is striking: then the whole picture, for what is bright.
            opts.survey = !views
                .iter()
                .any(|v| v.seen && v.doing.starts_with("STRIKING"));
            let img = eye::draw_with(w, 0, &opts);
            for (kind, form, place, near, wide) in shapes(&img, me.pos, o) {
                busy = true;
                let off = {
                    let p = V3::new(fx(place[0]), at.y, fx(place[1]));
                    s.off_look(p.sub(at))
                };
                let found = self.items.iter_mut().find(|i| {
                    // The same place; or more of the same going by, as a
                    // long wall does.
                    matches!(&i.what, What::Shape { kind: k, form: f, at: a, wide: ww }
                        if *k == kind
                            && ((a[0] - place[0]).hypot(a[1] - place[1]) < ww.max(wide).max(20.0)
                                || (*f == form && ran - i.last <= 12 * 60)))
                });
                match found {
                    Some(item) => {
                        item.last = ran;
                        if near < item.near {
                            (item.near, item.near_at) = (near, ran);
                            item.near_side = side_words(off);
                            if let What::Shape {
                                form: f,
                                at: a,
                                wide: ww,
                                ..
                            } = &mut item.what
                            {
                                (*f, *a, *ww) = (form, place, wide);
                            }
                        }
                    }
                    None => {
                        score += 1;
                        self.items.push(Item {
                            what: What::Shape {
                                kind,
                                form,
                                at: place,
                                wide,
                            },
                            first: ran,
                            last: ran,
                            side: side_words(off),
                            first_gap: near,
                            near,
                            near_at: ran,
                            near_side: side_words(off),
                        });
                    }
                }
            }
            for b in &img.bright {
                if b.metres < 3.0 || b.metres > 60.0 {
                    continue;
                }
                busy = true;
                let across = ((b.x - img.w as f32 * 0.5) / img.depth.focal)
                    .atan()
                    .to_degrees();
                let n = self.items.len();
                if !self
                    .items
                    .iter()
                    .any(|i| matches!(&i.what, What::Said(t) if t.starts_with(b.what)))
                {
                    self.say(
                        ran,
                        format!("{}, {:.0} m {}", b.what, b.metres, side_words(across)),
                    );
                }
                score += 2 * (self.items.len() - n) as u32;
            }
        }

        // Underfoot.
        let footed = crate::path::footed(w);
        let deep = crate::path::feet_water(&ground, me.pos);
        let water = if sim::water::afloat(&me, &ground) {
            2
        } else if deep > 0.1 {
            1
        } else {
            0
        };
        let here = ground_word(ground.material_under(me.pos));
        if footed || water == 2 {
            if water != self.water {
                if self.pending_water.is_some_and(|p| p.0 == water) {
                    let from = self.pending_water.map_or(ran, |p| p.1);
                    self.say_again(
                        from,
                        match (self.water, water) {
                            (_, 2) => "into deep water, swimming",
                            (0, 1) => "into shallow water",
                            (2, 1) => "into the shallows",
                            _ => "out of the water",
                        },
                    );
                    (self.water, self.pending_water) = (water, None);
                } else {
                    self.pending_water = Some((water, ran));
                }
            } else {
                self.pending_water = None;
            }
        }
        if footed && water == 0 && here != "shallow water" {
            match self.ground {
                None => self.ground = Some(here),
                Some(g) if g != here => {
                    if self.pending_ground.is_some_and(|p| p.0 == here) {
                        let from = self.pending_ground.map_or(ran, |p| p.1);
                        self.say(from, format!("{g} to {here} underfoot"));
                        (self.ground, self.pending_ground) = (Some(here), None);
                        score += 1;
                    } else {
                        self.pending_ground = Some((here, ran));
                    }
                }
                _ => self.pending_ground = None,
            }
        }
        // The trodden way, as the land is drawn and stood on.
        if footed && water == 0 {
            let on = ground.on_land(me.pos)
                && ground
                    .atlas()
                    .and_then(|a| a.land.as_ref())
                    .is_some_and(|l| {
                        m(l.sample(at.x, at.z).path) < m(sim::valley::land::PATH_HALF)
                    });
            if on != self.trodden {
                if self.pending_trodden.is_some_and(|p| p.0 == on) {
                    let from = self.pending_trodden.map_or(ran, |p| p.1);
                    self.say_again(
                        from,
                        if on {
                            "onto a trodden way"
                        } else {
                            "off the trodden way"
                        },
                    );
                    (self.trodden, self.pending_trodden) = (on, None);
                } else {
                    self.pending_trodden = Some((on, ran));
                }
            } else {
                self.pending_trodden = None;
            }
        }
        if footed {
            self.slope(m(at.y), ran, false);
        }

        // An edge with a drop past it, as `obs` tells it.
        let edge = s.edge_text();
        if !edge.is_empty() {
            busy = true;
            let words = edge
                .trim_start_matches('\n')
                .trim_start_matches("edge: ")
                .split("; ")
                .next()
                .unwrap_or("")
                .to_string();
            let place = [m(at.x), m(at.z)];
            let found = self.items.iter_mut().find(|i| {
                matches!(&i.what, What::Edge { at: a, .. }
                    if (a[0] - place[0]).hypot(a[1] - place[1]) < 25.0 || ran - i.last <= 3 * EVERY)
            });
            match found {
                Some(item) => {
                    item.last = ran;
                    if let What::Edge { at: a, .. } = &mut item.what {
                        *a = place;
                    }
                }
                None => {
                    score += 1;
                    self.items.push(Item {
                        what: What::Edge { words, at: place },
                        first: ran,
                        last: ran,
                        side: String::new(),
                        first_gap: 0.0,
                        near: 0.0,
                        near_at: ran,
                        near_side: String::new(),
                    });
                }
            }
        }

        // Sounds from off the walker's own body.
        let heard_to = self.heard_to;
        for h in s.heard.iter().filter(|h| h.frame > heard_to) {
            let (dx, dz) = (h.at[0] - m(me.pos.x), h.at[2] - m(me.pos.z));
            let gap = dx.hypot(dz);
            // Not the walker's own: nothing near the stretch just walked.
            let (hx, hz) = (h.at[0] + m(o.x), h.at[2] + m(o.z));
            let along = [m(at.x.sub(was.x)), m(at.z.sub(was.z))];
            let from = [hx - m(was.x), hz - m(was.z)];
            let len = along[0].powi(2) + along[1].powi(2);
            let t = if len > 0.01 {
                ((from[0] * along[0] + from[1] * along[1]) / len).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let own = (from[0] - t * along[0]).hypot(from[1] - t * along[1]);
            if own < 4.0 || !(4.0..=60.0).contains(&gap) {
                continue;
            }
            let Some(word) = sound_word(&h.name) else {
                continue;
            };
            busy = true;
            let lead = format!("heard {word},");
            if !self
                .items
                .iter()
                .any(|i| matches!(&i.what, What::Said(t) if t.starts_with(&lead)))
            {
                let off = s.off_look(V3::new(fx(dx), Fx::ZERO, fx(dz)));
                self.say(ran, format!("{lead} {gap:.0} m {}", side_words(off)));
                score += 2;
            }
        }
        self.heard_to = w.frame;

        if busy || self.items.len() > before {
            self.busy.push(ran);
        }
        self.went.push((ran, [m(at.x), m(at.z)], here));

        // A picture, if this look is one of the newest the walk has had.
        if score > 0 && ran >= 2 * 60 {
            let close = self.pictures.iter().position(|p| ran - p.at < APART);
            let replace = match close {
                Some(i) => (score > self.pictures[i].score).then_some(Some(i)),
                None if self.pictures.len() < PICTURES => Some(None),
                None => {
                    let least = (0..self.pictures.len())
                        .min_by_key(|&i| self.pictures[i].score)
                        .unwrap_or(0);
                    (score > self.pictures[least].score).then_some(Some(least))
                }
            };
            if let Some(slot) = replace {
                if let Some(i) = slot {
                    self.pictures.remove(i);
                }
                self.pictures.push(Picture {
                    score,
                    at: ran,
                    frame: w.frame,
                    snap: Box::new(s.snapshot()),
                });
            }
        }
    }

    /// A line that may be said again later (into water, and out of it).
    fn say_again(&mut self, at: u32, words: &str) {
        self.items.push(Item {
            what: What::Said(words.to_string()),
            first: at,
            last: at,
            side: String::new(),
            first_gap: 0.0,
            near: 0.0,
            near_at: at,
            near_side: String::new(),
        });
    }

    /// The ground's height underfoot (map metres): a long rise or fall is one
    /// line, from where it began, once it has turned or the walk is over.
    fn slope(&mut self, y: f32, ran: u32, end: bool) {
        let rising = self.peak.0 >= self.base.0;
        let further = if rising {
            y >= self.peak.0
        } else {
            y <= self.peak.0
        };
        if further && !end {
            self.peak = (y, ran);
            return;
        }
        let gone = self.peak.0 - self.base.0;
        let turned = (y - self.peak.0).abs() > 1.5;
        let level = ran.saturating_sub(self.peak.1) > 6 * 60;
        if !(turned || level || end) {
            return;
        }
        if gone.abs() >= SLOPE {
            let words = format!(
                "the ground {} about {:.0} m underfoot",
                if gone > 0.0 { "rose" } else { "fell" },
                gone.abs()
            );
            self.say_again(self.base.1, &words);
        }
        self.base = self.peak;
        self.peak = (y, ran);
    }

    /// The passage for a walk of `ran` frames, and its pictures on the strip.
    pub(crate) fn finish(
        mut self,
        s: &mut Session,
        ran: u32,
        held: Option<Held>,
    ) -> Option<String> {
        if ran < LONG {
            return None;
        }
        let y = m(s.w.players[0].pos.y.add(s.w.map_origin().y));
        self.slope(y, ran, false);
        self.slope(y, ran, true);

        // Stretches with nothing new and nothing near.
        let mut empties: Vec<(u32, u32)> = Vec::new();
        let mut marks: Vec<u32> = vec![0];
        marks.extend(&self.busy);
        marks.extend(self.items.iter().map(|i| i.first));
        marks.push(ran);
        marks.sort_unstable();
        for pair in marks.windows(2) {
            if pair[1] - pair[0] >= EMPTY {
                empties.push((pair[0], pair[1]));
            }
        }

        // (when, weight, words)
        let mut lines: Vec<(u32, f32, String)> = Vec::new();
        let mut far: Vec<&str> = Vec::new();
        for item in &self.items {
            let t = clock(item.first);
            let nearest = |item: &Item| {
                if item.near_at > item.first && item.near < 0.8 * item.first_gap {
                    format!(
                        "; nearest {:.0} m {} at {}",
                        metres(item.near),
                        item.near_side,
                        clock(item.near_at)
                    )
                } else {
                    String::new()
                }
            };
            match &item.what {
                What::Creature {
                    name,
                    ids,
                    doings,
                    raised,
                    ..
                } => {
                    let labels: Vec<String> = ids.iter().take(6).map(|e| e.label()).collect();
                    let labels = labels.join(" ");
                    let who = who(name, ids.len());
                    let mut what = doings.join(", then ");
                    if *raised > 0 {
                        what.push_str(&format!(
                            "; {} raised {}",
                            number(*raised),
                            if *raised == 1 {
                                "its head"
                            } else {
                                "their heads"
                            }
                        ));
                    }
                    if !what.is_empty() {
                        what = format!(", {what}");
                    }
                    lines.push((
                        item.first,
                        100.0 - item.near.min(90.0) * 0.6,
                        format!(
                            "{t} {who} ({labels}), {:.0} m {}{what}{}",
                            metres(item.first_gap),
                            item.side,
                            nearest(item)
                        ),
                    ));
                }
                What::Landmark { name, .. } => {
                    if item.near > FAR_LANDMARK && item.first == 0 {
                        if !far.contains(name) {
                            far.push(name);
                        }
                        continue;
                    }
                    lines.push((
                        item.first,
                        60.0 - item.near.min(500.0) * 0.1,
                        format!(
                            "{t} {name}, {:.0} m {}{}",
                            metres(item.first_gap),
                            item.side,
                            nearest(item)
                        ),
                    ));
                }
                What::Shape { form, .. } => {
                    let words = if item.last >= item.first + 6 * 60 {
                        format!(
                            "{t} to {} off and on: {form}, as near as {:.0} m {}",
                            clock(item.last),
                            metres(item.near),
                            item.near_side
                        )
                    } else {
                        format!("{t} {form}, {:.0} m {}", metres(item.near), item.near_side)
                    };
                    lines.push((item.first, 65.0 - item.near, words));
                }
                What::Said(w) => {
                    let weight = if w.starts_with("heard") || w.starts_with("something") {
                        65.0
                    } else if w.contains("water") || w.starts_with("the ground") {
                        45.0
                    } else {
                        25.0
                    };
                    lines.push((item.first, weight, format!("{t} {w}")));
                }
                What::Edge { words, .. } => {
                    let span = if item.last >= item.first + 4 * 60 {
                        format!("{t} to {} along the edge of a drop", clock(item.last))
                    } else {
                        t
                    };
                    lines.push((item.first, 50.0, format!("{span}: {words}")));
                }
            }
        }

        // At most about eight lines for ninety seconds.
        let room = (5 + ran / (30 * 60)).min(8) as usize;
        empties.sort_by_key(|(a, b)| std::cmp::Reverse(b - a));
        let empty_lines: Vec<(u32, String)> = empties
            .iter()
            .take(2)
            .map(|&(a, b)| {
                (
                    a + 1,
                    format!(
                        "{} to {}: {}, nothing near on the screen",
                        clock(a),
                        clock(b),
                        self.underfoot(a, b)
                    ),
                )
            })
            .collect();
        let far_line = (!far.is_empty()).then(|| (0, format!("0:00 far off: {}", far.join(", "))));
        let keep = room
            .saturating_sub(empty_lines.len() + usize::from(far_line.is_some()))
            .max(1);
        lines.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        lines.truncate(keep);
        let mut told: Vec<(u32, String)> = lines.into_iter().map(|(t, _, w)| (t, w)).collect();
        told.extend(far_line);
        told.extend(empty_lines);
        told.sort_by_key(|(t, _)| *t);
        let count = told.len();

        let mut out = String::from("\n  on the way:");
        for (_, line) in &told {
            out.push_str("\n    ");
            out.push_str(line);
        }

        // The pictures, on the strip in the order they were taken.
        self.pictures.sort_by_key(|p| p.at);
        let mut shots = Vec::new();
        for p in self.pictures.drain(..) {
            let mut snap = p.snap;
            snap.held = held.clone();
            if let Some(n) = s.keep_picture(
                p.frame,
                "passed".into(),
                format!("on the way, {}", clock(p.at)),
                snap,
            ) {
                shots.push(format!("{} shot {n}", clock(p.at)));
            }
        }
        if !shots.is_empty() {
            out.push_str(&format!("\n    pictures: {}", shots.join(", ")));
        }

        // For the rig's log, never the tester.
        let (gap, at) = match empties.first() {
            Some(&(a, b)) => {
                let mid = (a + b) / 2;
                let place = self
                    .went
                    .iter()
                    .min_by_key(|(t, _, _)| t.abs_diff(mid))
                    .map_or([0.0; 2], |w| w.1);
                (b - a, format!(" at=@{:.0},{:.0}", place[0], place[1]))
            }
            None => (0, String::new()),
        };
        s.side.push(format!(
            "passed walk={}s lines={count} empty={}s{at} ahead={}/{}",
            ran / 60,
            gap / 60,
            self.looks.1,
            self.looks.0
        ));
        Some(out)
    }

    /// What was most underfoot between two moments.
    fn underfoot(&self, a: u32, b: u32) -> String {
        let mut counts: Vec<(&str, usize)> = Vec::new();
        for (_, _, g) in self.went.iter().filter(|w| w.0 >= a && w.0 <= b) {
            match counts.iter_mut().find(|c| c.0 == *g) {
                Some(c) => c.1 += 1,
                None => counts.push((g, 1)),
            }
        }
        counts.iter().max_by_key(|c| c.1).map_or_else(
            || "open ground".to_string(),
            |c| format!("{} underfoot", c.0),
        )
    }
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v * 65536.0).round() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wet_cues_describe_the_sound_without_naming_an_attacker() {
        use sound::foley::{Foley, Kind};
        let heard = |kind| {
            let patch = sound::Patch::Foley(Foley {
                kind,
                seed: 1,
                load: 0.25,
            });
            sound_word(&patch.name()).unwrap()
        };
        assert_eq!(heard(Kind::Intake { ticks: 15 }), "a wet intake of breath");
        assert_eq!(heard(Kind::Spurt { ticks: 5 }), "a wet pop");
        assert_eq!(sound_word("wet w0.5").as_deref(), Some("a wet sound"));
    }

    /// On the wake spot facing the fall, the Brackenmaw put where the test
    /// says (map metres) or left where it wakes, 90 m ahead.
    fn with_a_maw(at: Option<(f32, f32)>) -> Session {
        let mut s = Session::new();
        s.run("start underfall champion");
        let w = s.world_mut();
        w.critters = sim::critter::Critters::NONE;
        w.bred.on = false;
        if let Some((x, z)) = at {
            let o = s.w.map_origin();
            let ground = s.w.terrain();
            let p = V3::new(fx(x).sub(o.x), fx(12.0), fx(z).sub(o.z));
            let y = ground.ground_under(p);
            let maw = s.world_mut().monsters.iter_mut().flatten().next();
            maw.expect("a maw").pos = V3::new(p.x, y, p.z);
        }
        s
    }

    /// Nothing alive: only the ground to tell of.
    fn empty_world() -> Session {
        let mut s = Session::new();
        s.run("start underfall champion");
        let w = s.world_mut();
        w.critters = sim::critter::Critters::NONE;
        w.monsters = Default::default();
        w.bred.on = false;
        s
    }

    fn passage(mut s: Session) -> String {
        let mut walk = Walk::new(&s);
        for ran in (0..LONG).step_by(EVERY as usize) {
            walk.watch(&s, ran);
        }
        walk.finish(&mut s, 30 * 60, None).expect("a long walk")
    }

    #[test]
    fn a_creature_on_the_screen_is_named_with_its_side_and_time() {
        let said = passage(with_a_maw(None));
        let line = said
            .lines()
            .find(|l| l.contains("brackenmaw"))
            .unwrap_or_else(|| panic!("{said}"));
        assert!(
            line.trim().starts_with("0:00 a brackenmaw (m0), "),
            "{line}"
        );
        assert!(line.contains(" m ahead"), "{line}");
    }

    #[test]
    fn a_creature_behind_is_not_named() {
        let said = passage(with_a_maw(Some((-21.0, -40.0))));
        assert!(!said.contains("brackenmaw"), "{said}");
    }

    #[test]
    fn a_creature_behind_the_hill_is_not_named() {
        // The builder's hill on the west shore (`tests/landmarks.rs`): the
        // same creature before it is named, behind it is not.
        let before = passage(with_a_maw(Some((-76.0, 164.0))));
        assert!(before.contains("brackenmaw"), "{before}");
        let behind = passage(with_a_maw(Some((-178.0, 427.0))));
        assert!(!behind.contains("brackenmaw"), "{behind}");
    }

    #[test]
    fn an_empty_stretch_is_said() {
        let mut s = Session::new();
        s.run("start underfall champion");
        let walk = Walk::new(&s);
        let said = walk.finish(&mut s, 30 * 60, None).expect("a long walk");
        assert!(
            said.contains("0:00 to 0:30: open ground, nothing near on the screen"),
            "{said}"
        );
        assert!(s.side.iter().any(|l| l.starts_with("passed walk=30s")));
    }

    #[test]
    fn a_change_underfoot_is_said() {
        let mut s = Session::new();
        s.run("start underfall_lake champion");
        // Nobody to pass: a crowded lake's list leaves the last lines out.
        s.world_mut().bred.on = false;
        let mut walk = Walk::new(&s);
        walk.watch(&s, 0);
        walk.watch(&s, EVERY);
        let said = walk.finish(&mut s, LONG, None).expect("a long walk");
        assert!(said.contains("into deep water, swimming"), "{said}");

        let mut s = empty_world();
        let mut walk = Walk::new(&s);
        walk.ground = Some("snow");
        walk.watch(&s, 0);
        walk.watch(&s, EVERY);
        for (y, t) in [(46.0, 1), (52.0, 2), (58.0, 3)] {
            walk.slope(y, t * 60, false);
        }
        walk.base.0 = 45.0;
        let said = walk.finish(&mut s, LONG, None).expect("a long walk");
        assert!(said.contains("snow to "), "{said}");
        assert!(said.contains("the ground "), "{said}");
    }
}
