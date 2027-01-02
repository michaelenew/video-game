//! **A fighter's fall, as the sim keeps it**: thrown, floored, and how they got
//! up. [`crate::exchange`] tells it beside the blow that did it.
//!
//! Read from `Player::impact_recovery` and `Player::recovery_open_for` a frame
//! apart. Every time is frames after the blow landed (its impact freeze included,
//! since nobody may act in it either). An input counts for the frame it is given
//! on, and its effect is in the world after that frame.

use std::fmt::Write;

use sim::state::{Action, ImpactRecovery};
use sim::{Input, World, water};

/// How a fall ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum End {
    /// Righted by a jump in flight, this many frames after it was first allowed.
    Righted(u16),
    /// Jumped up off the floor, this many frames into the window.
    Jumped(u16),
    /// Rolled out along the floor, this many frames into the window.
    Rolled(u16),
    /// Let the window go by and stood up.
    Stood,
    /// Never came to a floor: the flight's own limit gave control back.
    TimedOut,
    /// Came down in water, or got aboard something.
    Caught,
    /// Another blow, hold or stagger took its place.
    Struck,
    /// Felled (no health left) before getting up.
    Felled,
}

/// One fall. Times are frames after the blow.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fall {
    /// The frame the blow landed.
    pub at: u32,
    /// The first time a jump would have righted it in flight.
    pub air_open: Option<u32>,
    /// When it was on the floor.
    pub landed: Option<u32>,
    /// When a jump or a roll was first allowed on the floor, and for how long.
    pub floor_open: Option<(u32, u16)>,
    /// When it began to stand up by itself.
    pub rising: Option<u32>,
    pub end: Option<(u32, End)>,
    /// Jumps and rolls pressed while none was allowed; the sim drops them.
    pub too_soon: u32,
    /// The run stopped with the fall still going, this long after the blow.
    pub cut: u32,
}

/// Which half of the floor's window a recovery was pressed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Half {
    Early,
    Late,
}

fn secs(f: u32) -> String {
    format!("{:.1} s ({f} f)", f as f32 / 60.0)
}

impl Fall {
    /// Early or late, for a jump or a roll off the floor.
    pub fn half(&self) -> Option<Half> {
        let (_, window) = self.floor_open?;
        match self.end?.1 {
            End::Jumped(k) | End::Rolled(k) if k * 2 < window => Some(Half::Early),
            End::Jumped(_) | End::Rolled(_) => Some(Half::Late),
            _ => None,
        }
    }

    /// Frames from landing until control came back (or the run stopped).
    pub fn on_floor(&self) -> u32 {
        let end = self.end.map_or(self.cut, |(t, _)| t);
        self.landed.map_or(0, |l| end.saturating_sub(l))
    }

    /// The fall in words, no full stop.
    pub fn text(&self) -> String {
        let last = self.end.map_or(self.cut, |(t, _)| t);
        let air = self.landed.unwrap_or(last);
        let mut s = format!("THROWN: {} in the air", secs(air));
        match (self.air_open, self.end) {
            (Some(open), Some((_, End::Righted(k)))) => write!(
                s,
                ", a jump could right you from {} after the blow and yours did, {k} f into that chance",
                secs(open)
            ),
            (Some(open), _) => write!(
                s,
                ", a jump could have righted you from {} after the blow, not used",
                secs(open)
            ),
            (None, _) => write!(s, ", no chance to recover in the air"),
        }
        .unwrap();
        if let Some(l) = self.landed {
            write!(s, "; FLOORED {} after the blow, prone", secs(l)).unwrap();
            match self.floor_open {
                Some((open, window)) => write!(
                    s,
                    ": {} before you could act, then {} to jump or roll",
                    secs(open - l),
                    secs(u32::from(window))
                ),
                None => write!(s, ": never got the chance to act"),
            }
            .unwrap();
            if self.floor_open.is_some() && self.half().is_none() {
                s.push_str(", not used");
            }
        }
        let used = |k: u16| {
            let window = self.floor_open.map_or(0, |w| w.1);
            let half = match self.half() {
                Some(Half::Late) => "late",
                _ => "early",
            };
            format!("{k} f into the {window} f window, {half}")
        };
        match self.end {
            None => s.push_str("; the run ended before you were up"),
            Some((t, end)) => {
                let t = secs(t);
                match end {
                    End::Righted(_) => write!(s, "; RIGHTED IN THE AIR {t} after the blow"),
                    End::Jumped(k) => {
                        write!(s, "; ROSE {t} after the blow with a jump, {}", used(k))
                    }
                    End::Rolled(k) => write!(s, "; ROLLED OUT {t} after the blow, {}", used(k)),
                    End::Stood => write!(s, "; ROSE {t} after the blow by itself, free to act"),
                    End::TimedOut => {
                        write!(s, "; free to act {t} after the blow, still in the air")
                    }
                    End::Caught => {
                        write!(s, "; the fall ended {t} after the blow in water or aboard")
                    }
                    End::Struck => {
                        write!(s, "; another blow or hold cut the fall short {t} after it")
                    }
                    End::Felled => write!(
                        s,
                        "; you were felled {t} after the blow, before you were up"
                    ),
                }
                .unwrap();
            }
        }
        if self.too_soon > 0 {
            write!(
                s,
                "; {} press{} too soon did nothing",
                self.too_soon,
                if self.too_soon == 1 { "" } else { "es" }
            )
            .unwrap();
        }
        s
    }
}

/// Every fall of the first fighter, as a run is read.
#[derive(Default)]
pub struct Falls {
    pub all: Vec<Fall>,
    /// What was held the frame before, for press edges.
    held: u16,
}

impl Falls {
    /// One frame. The index of the fall that began on it, if one did.
    pub fn observe(
        &mut self,
        before: &World,
        input: Input,
        after: &World,
        felled: bool,
    ) -> Option<usize> {
        let (b, a) = (&before.players[0], &after.players[0]);
        let pressed = input.bits & !self.held;
        self.held = input.bits;
        let (was, is) = (b.impact_recovery(), a.impact_recovery());
        if was == ImpactRecovery::None {
            if matches!(is, ImpactRecovery::Airborne { .. }) {
                self.all.push(Fall {
                    at: after.frame,
                    ..Fall::default()
                });
                return Some(self.all.len() - 1);
            }
            return None;
        }
        let fall = self.all.last_mut().filter(|f| f.end.is_none())?;
        let t = after.frame - fall.at;
        fall.cut = t;
        let roll = pressed & Input::SHIFT != 0 && input.move_axis() != (0, 0);
        let locked = matches!(
            was,
            ImpactRecovery::Airborne { can_recover: false }
                | ImpactRecovery::Prone { can_recover: false }
        );
        if locked && (pressed & Input::SPACE != 0 || roll) {
            fall.too_soon += 1;
        }
        if felled {
            fall.end = Some((t, End::Felled));
            return None;
        }
        match is {
            ImpactRecovery::Airborne { can_recover: true } => {
                fall.air_open.get_or_insert(t);
            }
            ImpactRecovery::Prone { can_recover } => {
                fall.landed.get_or_insert(t);
                if can_recover && fall.floor_open.is_none() {
                    let gone = a.recovery_open_for().unwrap_or(0);
                    fall.floor_open = Some((t, gone + a.action.frames_left()));
                }
            }
            ImpactRecovery::Rising => {
                fall.rising.get_or_insert(t);
            }
            ImpactRecovery::Airborne { can_recover: false } => {}
            ImpactRecovery::None => {
                let k = b.recovery_open_for();
                let end = if matches!(
                    a.action,
                    Action::HitStun { .. }
                        | Action::Stagger { .. }
                        | Action::Held { .. }
                        | Action::BlockStun { .. }
                ) {
                    End::Struck
                } else if b.aboard() || water::afloat(b, &before.terrain()) {
                    End::Caught
                } else {
                    match (was, k) {
                        (ImpactRecovery::Airborne { .. }, Some(k))
                            if b.action.frames_left() > 1 =>
                        {
                            End::Righted(k)
                        }
                        (ImpactRecovery::Airborne { .. }, _) => End::TimedOut,
                        (ImpactRecovery::Prone { .. }, Some(k)) => {
                            if matches!(a.action, Action::Dodge { .. }) {
                                End::Rolled(k)
                            } else {
                                End::Jumped(k)
                            }
                        }
                        (ImpactRecovery::Prone { .. }, None) => End::Struck,
                        _ => End::Stood,
                    }
                };
                fall.end = Some((t, end));
            }
        }
        None
    }
}

/// The falls of one try, counted for its summary line.
pub fn tally<'a>(falls: impl Iterator<Item = &'a Fall>) -> String {
    let (mut thrown, mut floored, mut floor, mut air) = (0, 0, 0, 0);
    let (mut early, mut late, mut stood, mut soon) = (0, 0, 0, 0);
    for f in falls {
        thrown += 1;
        floored += u32::from(f.landed.is_some());
        floor += f.on_floor();
        soon += f.too_soon;
        match (f.half(), f.end) {
            (Some(Half::Early), _) => early += 1,
            (Some(Half::Late), _) => late += 1,
            (None, Some((_, End::Righted(_)))) => air += 1,
            (None, Some((_, End::Stood))) => stood += 1,
            _ => {}
        }
    }
    if thrown == 0 {
        return "never thrown off your feet".into();
    }
    format!(
        "thrown {thrown}, floored {floored}, {:.1} s on the floor; recoveries: {air} in the air, \
         {early} early and {late} late off the floor, {stood} by waiting; presses too soon {soon}",
        floor as f32 / 60.0
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stood() -> Fall {
        Fall {
            at: 100,
            air_open: Some(20),
            landed: Some(40),
            floor_open: Some((50, 20)),
            rising: Some(70),
            end: Some((84, End::Stood)),
            ..Fall::default()
        }
    }

    #[test]
    fn a_fall_waited_out_reads_thrown_floored_rose() {
        let s = stood().text();
        let at = |w: &str| s.find(w).unwrap_or_else(|| panic!("{w} missing from {s}"));
        assert!(at("THROWN: 0.7 s (40 f) in the air") < at("FLOORED 0.7 s (40 f) after the blow"));
        assert!(
            at("0.2 s (10 f) before you could act, then 0.3 s (20 f)") < at("ROSE 1.4 s (84 f)")
        );
        assert_eq!(stood().on_floor(), 44);
        assert_eq!(stood().half(), None);
    }

    #[test]
    fn a_recovery_is_early_in_the_windows_first_half_and_late_in_its_second() {
        let with = |end| Fall {
            end: Some((60, end)),
            ..stood()
        };
        assert_eq!(with(End::Rolled(9)).half(), Some(Half::Early));
        assert_eq!(with(End::Jumped(10)).half(), Some(Half::Late));
        assert!(
            with(End::Rolled(9)).text().contains(
                "ROLLED OUT 1.0 s (60 f) after the blow, 9 f into the 20 f window, early"
            )
        );
        let falls = [with(End::Rolled(9)), with(End::Jumped(10)), stood()];
        assert_eq!(
            tally(falls.iter()),
            "thrown 3, floored 3, 1.4 s on the floor; recoveries: 0 in the air, 1 early and 1 late off the floor, 1 by waiting; presses too soon 0"
        );
        assert_eq!(tally([].iter()), "never thrown off your feet");
    }
}
