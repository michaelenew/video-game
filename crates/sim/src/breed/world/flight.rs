//! Harrowgate's three small grazers are separate bodies. A warning parts
//! them to either side of the run. A blow sends the neighbours running too.

use super::{HARROW_HOME, Live, Place, Pool, Subject, homes, stone, stone_cue};
use crate::breed::herd::Note;
use crate::fixed::Fx;
use crate::math::{V3, flat_segment_nearest, wide_flat_dist, wide_normalized};
use crate::tuning;

pub(super) fn grazer(l: &Live) -> bool {
    l.surface & HARROW_HOME != 0 && homes::first_small_index(l.kind as usize).is_some()
}

#[derive(Default)]
pub(super) struct Alarm {
    lane: Option<stone::Line>,
    hit: Option<V3>,
}

impl Alarm {
    // Once for all of them, before any brain consumes a blow or the
    // charging body moves. Only the first frame of the tell sets them off.
    pub(super) fn hear(pool: &Pool, now: i32, map_origin: V3, place: &dyn Place) -> Self {
        let mut alarm = Self::default();
        if pool.first_hunt.at_harrowgate() {
            for l in &pool.live {
                if !l.here() || !homes::is_first_hunt_kind(l.kind as usize) {
                    continue;
                }
                if l.kind as usize == homes::FIRST_HUNT && l.act == 3 && l.act_a == 1 {
                    alarm.lane = stone_cue(l, now, map_origin, place).and_then(|c| c.line);
                }
                if l.alive() && l.brain.just_struck() || l.died() == Some(1) {
                    alarm.hit = Some(l.pos());
                }
            }
        }
        alarm
    }

    // Like a herd on the Shelf they never throw. Keep the bearing of
    // danger and the time left to run in the throw word. No world point
    // survives a frame, so a shift of origin cannot change the escape.
    pub(super) fn flight(&self, l: &Live, home: V3, fighters: &[Subject]) -> Option<Note> {
        if !grazer(l) {
            return None;
        }
        let at = l.pos();
        let near = tuning::herd_burst_reach();
        let lane = self.lane.and_then(|line| {
            let end = line.from.add(line.dir.scale(line.length));
            let foot = flat_segment_nearest(at, line.from, end);
            if wide_flat_dist(at, foot) > near {
                return None;
            }
            let side = V3::new(line.dir.z.neg(), Fx::ZERO, line.dir.x);
            let across = at.sub(foot).dot(side);
            let nose = V3::from_turns(l.facing());
            // On the centre line, take the side that needs less turning.
            let right = if across.abs() < tuning::grazer_lane_centre() {
                nose.dot(side)
            } else {
                across
            };
            Some(if right >= Fx::ZERO {
                side
            } else {
                side.scale(Fx::ONE.neg())
            })
        });
        let old = Note::of(l.dist);
        let alarmed = || {
            let who = fighters.iter().min_by_key(|f| wide_flat_dist(f.at, at))?;
            let close = old.clock == 0 && wide_flat_dist(who.at, at) <= tuning::herd_lane();
            if !close
                && !l.brain.just_struck()
                && self.hit.is_none_or(|hit| wide_flat_dist(hit, at) > near)
            {
                return None;
            }
            let away = at.sub(who.at);
            let dir = wide_normalized(V3::new(away.x, Fx::ZERO, away.z));
            Some(if dir == V3::ZERO {
                V3::from_turns(l.facing())
            } else {
                dir
            })
        };
        let Some(mut away) = lane.or_else(alarmed) else {
            return (old.clock > 0).then_some(old);
        };
        // Repeated blows can drive them around the pasture, never all
        // the way back to camp. Peel along the edge instead of turning
        // directly back into the hunter.
        let run = tuning::herd_burst();
        if wide_flat_dist(home, at.add(away.scale(run))) > tuning::first_hunt_leash() {
            let to = home.sub(at);
            let side = V3::new(to.z.neg(), Fx::ZERO, to.x);
            let along = if side.dot(away) >= Fx::ZERO {
                to.add(side)
            } else {
                to.sub(side)
            };
            away = wide_normalized(V3::new(along.x, Fx::ZERO, along.z));
        }
        Some(Note {
            him: Some(away.scale(run.neg())),
            clock: tuning::herd_gathers().clamp(1, 255),
        })
    }
}
