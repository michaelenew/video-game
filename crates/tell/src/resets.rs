//! **When the first hunt's animal healed because nobody was near**: from a
//! tape, every frame the animal's health jumped up, with what the fighter
//! was doing in the run-up. The animal heals to full once no fighter is
//! within `FirstHuntLeft` of its mark and none within `FirstHuntLeash` of
//! itself (`breed::world`, the first hunt's reset). For each: its health
//! before and after (of its full), how long the fighter had been beyond both
//! ranges, and the farthest it went from the mark meanwhile.

use sim::breed::{homes, world};
use sim::replay::Tape;
use sim::{Fx, World};

fn flat(a: sim::V3, b: sim::V3) -> f32 {
    let (dx, dz) = (a.x.sub(b.x), a.z.sub(b.z));
    dx.to_f32_for_render().hypot(dz.to_f32_for_render())
}

#[derive(Default)]
struct Run {
    /// Frames since the fighter was last within reach of the animal or its mark.
    away_since: Option<u32>,
    far: f32,
    lowest: i32,
    out: Vec<String>,
    last: Option<i32>,
    ep: Option<Episode>,
}

struct Episode {
    first: u32,
    last_rise: u32,
    from: i32,
    to: i32,
    since: u32,
    to_mark_start: f32,
    to_mark_end: f32,
    far: f32,
}

impl Run {
    fn close(&mut self) {
        let Some(e) = self.ep.take() else {
            return;
        };
        self.out.push(format!(
            "frame {} ({:.0} s): the animal healed {} -> {} of {} over {:.0} s; it began {:.1} s after the fighter was last within reach of it or its mark ({:.0} m from the mark then, {:.0} m at the end, farthest {:.0} m)",
            e.first,
            e.first as f32 / 60.0,
            e.from,
            e.to,
            world::health_of(homes::FIRST_HUNT),
            (e.last_rise - e.first) as f32 / 60.0,
            e.since as f32 / 60.0,
            e.to_mark_start,
            e.to_mark_end,
            e.far,
        ));
    }
}

pub fn tell_resets(tape: &Tape) -> Result<String, String> {
    let start = tape.world()?;
    let mut books = regions::Ledger::for_tape(tape, &start, false);
    let mut run = Run::default();
    let end = tape.play(&mut books, |_, _, after: &World| {
        let Some(slot) = after.bred.slot_of(homes::FIRST_HUNT) else {
            return;
        };
        let l = &after.bred.live[slot];
        if !l.alive() {
            return;
        }
        let (mx, mz) = homes::HARROW_HUNT_MARK;
        let mark = sim::V3::new(sim::arena::cm(mx * 100), Fx::ZERO, sim::arena::cm(mz * 100))
            .sub(after.map_origin());
        let me = after.players[0].pos;
        let (to_mark, to_it) = (flat(me, mark), flat(me, world::stands(l)));
        let left = sim::tuning::first_hunt_left().to_f32_for_render();
        let leash = sim::tuning::first_hunt_leash().to_f32_for_render();
        let health = i32::from(l.health);
        if to_mark > left && to_it > leash {
            if run.away_since.is_none() {
                run.away_since = Some(after.frame);
                run.far = 0.0;
                run.lowest = run.last.unwrap_or(health);
            }
            run.far = run.far.max(to_mark);
        } else if run.away_since.is_some() && after.frame > run.away_since.unwrap() + 1 {
            // Back within reach: the absence is over, healed or not.
            run.away_since = None;
        }
        // A rise of the animal's health: it heals a few points each second, so
        // an episode is the rises with under a second and a bit between them.
        if run.last.is_some_and(|prev| health > prev) {
            match &mut run.ep {
                Some(e) if after.frame - e.last_rise <= 70 => {
                    e.to = health;
                    e.last_rise = after.frame;
                    e.to_mark_end = to_mark;
                    e.far = e.far.max(run.far);
                }
                _ => {
                    let since = run.away_since.map_or(0, |f| after.frame - f);
                    run.close();
                    run.ep = Some(Episode {
                        first: after.frame,
                        last_rise: after.frame,
                        from: run.last.unwrap_or(health),
                        to: health,
                        since,
                        to_mark_start: to_mark,
                        to_mark_end: to_mark,
                        far: run.far,
                    });
                }
            }
        } else if run
            .ep
            .as_ref()
            .is_some_and(|e| after.frame - e.last_rise > 70)
        {
            run.close();
        }
        run.last = Some(health);
    })?;
    run.close();
    let _ = end;
    Ok(if run.out.is_empty() {
        "no reset: the animal never healed by more than 20 in this tape".into()
    } else {
        run.out.join("\n")
    })
}
