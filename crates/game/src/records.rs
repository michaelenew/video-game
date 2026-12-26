//! **The best times of the challenge courses**: the player's, not the
//! fight's, kept the way trophies are (`trophies`) -- a file beside the
//! settings on a desktop, local storage on the page (`platform`).
//!
//! A line a course: `champion sword = 274`, in frames.

use crate::platform;
use bevy::prelude::Resource;
use std::collections::BTreeMap;

/// How many frames past the finish a time is written, online: past any
/// rollback, as a trophy waits.
const SETTLED: u32 = 24;

/// How the run that has just stopped compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Finish {
    pub course: usize,
    /// Frame the clock started on: which run this is.
    pub run: u32,
    pub time: u32,
    /// The best before it.
    pub before: Option<u32>,
}

impl Finish {
    pub fn is_best(&self) -> bool {
        self.before.is_none_or(|b| self.time < b)
    }
}

#[derive(Clone, Debug, Default, Resource)]
pub struct Records {
    best: BTreeMap<String, u32>,
    /// The run on the screen's finish, and whether it has been written.
    pub finish: Option<Finish>,
    written: bool,
}

fn key(course: &sim::targets::Course) -> String {
    format!("{} {}", sim::replay::class_slug(course.class), course.slug)
}

impl Records {
    pub fn load() -> Records {
        platform::load_times()
            .map(|text| Records::from_text(&text))
            .unwrap_or_default()
    }

    pub fn from_text(text: &str) -> Records {
        let mut best = BTreeMap::new();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if let Some((name, frames)) = line.split_once('=')
                && let Ok(frames) = frames.trim().parse::<u32>()
                && frames > 0
            {
                best.insert(name.trim().to_string(), frames);
            }
        }
        Records {
            best,
            ..Records::default()
        }
    }

    pub fn to_text(&self) -> String {
        let mut out =
            String::from("# Best times: class course = frames. Written by the game.\n");
        for (name, frames) in &self.best {
            out.push_str(&format!("{name} = {frames}\n"));
        }
        out
    }

    pub fn best(&self, course: &sim::targets::Course) -> Option<u32> {
        self.best.get(&key(course)).copied()
    }

    /// Watch the world for the runner `me`'s finish. `online` waits until no
    /// rollback can take it back before writing it down.
    pub fn watch(&mut self, w: &sim::World, me: usize, online: bool) {
        let Some(s) = w.standing_course().filter(|s| s.runner == me) else {
            self.finish = None;
            return;
        };
        let run = w.course[me].started;
        let Some(time) = s.time else {
            self.finish = None;
            return;
        };
        let new = self
            .finish
            .is_none_or(|f| (f.course, f.run, f.time) != (s.number, run, time));
        if new {
            self.finish = Some(Finish {
                course: s.number,
                run,
                time,
                before: self.best(s.course),
            });
            self.written = false;
        }
        let ended = run.saturating_sub(1) + time;
        if self.written || (online && w.frame.saturating_sub(ended) < SETTLED) {
            return;
        }
        self.written = true;
        if self.finish.is_some_and(|f| f.is_best()) {
            self.best.insert(key(s.course), time);
            platform::save_times(&self.to_text());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_round_trips_and_nonsense_loses_only_itself() {
        let r = Records::from_text("champion sword = 274\ngarbage\nchampion spear = 0\n");
        let again = Records::from_text(&r.to_text());
        assert_eq!(again.best, r.best);
        assert_eq!(r.best.len(), 1);
        assert_eq!(r.best(&sim::targetcourses::COURSES[0]), Some(274));
    }
}
