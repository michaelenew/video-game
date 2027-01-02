//! **One fight as the fight sheet's row, read from what happened**: the six
//! columns of docs/context/creatures/fight-sheet.md, filled from the exchanges
//! [`crate::exchange`] read, so a real walk can sit beside the designed row.
//!
//! The observed numbers are counted off the run. Three figures come from the
//! game's move tables to set them against, and say so: the window a warning
//! leaves, a recovery's full length and the length of the fighter's blow.
//! What was worked out and not read off a field is marked [`GUESS`].

use std::collections::BTreeMap;
use std::fmt::Write;

use sim::tuning::HUMAN_REACTION_FRAMES;

use crate::exchange::Exchange;
use crate::opening::{self, Opening};

pub const HEAD: &str =
    "OBSERVED ROW (the fight sheet's columns; docs/context/creatures/fight-sheet.md)";

/// Put after a fact that was worked out.
pub const GUESS: &str = "[inferred]";

/// One of the fighter's blows that took health off the animal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub in_recovery: bool,
    pub damage: i32,
}

/// The fighter's blow, off the move table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    pub name: &'static str,
    pub startup: i32,
    pub active: i32,
    pub recovery: i32,
}

impl Blow {
    fn length(&self) -> i32 {
        self.startup + self.active + self.recovery
    }
}

/// One try at one animal.
pub struct Row<'a> {
    pub name: &'a str,
    pub attempt: u32,
    /// Tries at this animal in the whole run.
    pub tries: usize,
    pub exchanges: &'a [Exchange],
    pub hits: &'a [Hit],
    /// Its health at full, if it has one number for it.
    pub health: Option<i32>,
    /// Its health when last seen in this try.
    pub left: Option<i32>,
    /// The least it was seen with: one left alone heals.
    pub lowest: Option<i32>,
    pub died: Option<u32>,
    /// The frame the fighter was felled.
    pub felled: Option<u32>,
    /// The blow thrown most often during its moves.
    pub blow: Option<Blow>,
}

fn s(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// The exchanges by the move's name, in the order each was first met.
fn by_move(all: &[Exchange]) -> Vec<(&str, Vec<&Exchange>)> {
    let mut out: Vec<(&str, Vec<&Exchange>)> = Vec::new();
    for e in all {
        match out.iter_mut().find(|(name, _)| *name == e.mv) {
            Some((_, of)) => of.push(e),
            None => out.push((&e.mv, vec![e])),
        }
    }
    out
}

fn median(sorted: &[i32]) -> f32 {
    let n = sorted.len();
    (sorted[(n - 1) / 2] + sorted[n / 2]) as f32 / 2.0
}

/// "3 x 12, 1 x 9": how many blows took how much.
fn damages(hits: &[Hit], in_recovery: bool) -> String {
    let mut of: BTreeMap<i32, usize> = BTreeMap::new();
    for h in hits.iter().filter(|h| h.in_recovery == in_recovery) {
        *of.entry(h.damage).or_default() += 1;
    }
    let n: usize = of.values().sum();
    if n == 0 {
        return "0".into();
    }
    let each: Vec<String> = of.iter().rev().map(|(d, n)| format!("{n} x {d}")).collect();
    format!("{n} ({})", each.join(", "))
}

impl Row<'_> {
    /// The warned moves that struck, and so could be avoided or taken.
    fn struck(&self) -> Vec<&Exchange> {
        self.exchanges.iter().filter(|e| e.gap.is_some()).collect()
    }

    fn dodges(&self) -> String {
        let (all, struck) = (self.exchanges.len(), self.struck());
        let missed: Vec<&&Exchange> = struck.iter().filter(|e| !e.landed).collect();
        let taken = struck.len() - missed.len();
        let part = struck.iter().filter(|e| e.landed && e.turned > 0).count();
        let dodged = missed.iter().filter(|e| e.dodged).count();
        let early = missed.iter().filter(|e| e.dodged && e.dodges == 0).count();
        let guarded = missed.iter().filter(|e| !e.dodged && e.guarded).count();
        let plain = missed.iter().filter(|e| !e.dodged && !e.guarded);
        let (off, rest): (Vec<&&&Exchange>, Vec<&&&Exchange>) =
            plain.partition(|e| e.on_mark == Some(false));
        let made: u32 = self.exchanges.iter().map(|e| e.dodges).sum();
        let mut out = format!("faced {all} warned move{}", s(all));
        if struck.len() < all {
            write!(
                out,
                ", {} of which never struck (ended in the windup)",
                all - struck.len()
            )
            .unwrap();
        }
        write!(
            out,
            "; avoided {} of {} {GUESS}: {dodged} by your dodge{}, {} off its mark, {guarded} by your guard, {} by distance or place; taken {taken}: {} in full, {part} with armour taking some; dodges made in its warned moves: {made}",
            missed.len(),
            struck.len(),
            if early > 0 {
                format!(" ({early} of them begun before the warning)")
            } else {
                String::new()
            },
            off.len(),
            rest.len(),
            taken - part,
        )
        .unwrap();
        out
    }

    fn windows(&self) -> String {
        let react = i32::from(HUMAN_REACTION_FRAMES);
        let each = by_move(self.exchanges).into_iter().map(|(name, of)| {
            let startup = of[0].startup;
            let allowed = format!(
                "the move table allows {} f ({react} to {startup} f: after a {react} f reaction, before its strike)",
                (startup - react).max(0)
            );
            let mut at: Vec<i32> = of.iter().filter_map(|e| e.dodge_at).collect();
            at.sort_unstable();
            if at.is_empty() {
                return format!("{name}: no dodge pressed in {}; {allowed}", of.len());
            }
            let clean = of
                .iter()
                .filter(|e| e.dodge_at.is_some() && e.gap.is_some() && !e.landed)
                .count();
            format!(
                "{name}: pressed {} / {} / {} f after its warning (min / median / max over {} of {}, {clean} of them avoided); {allowed}",
                at[0],
                median(&at),
                at[at.len() - 1],
                at.len(),
                of.len(),
            )
        });
        let each: Vec<String> = each.collect();
        format!("{GUESS} {}", each.join(" | "))
    }

    fn hits_needed(&self) -> String {
        let n = self.hits.len();
        let total: i32 = self.hits.iter().map(|h| h.damage).sum();
        let end = match (self.died, self.health, self.left) {
            (Some(_), Some(full), _) => format!("the animal fell ({full} health at full)"),
            (Some(_), None, _) => "the animal fell".to_string(),
            (None, Some(full), Some(left)) => {
                let lowest = self.lowest.filter(|low| *low < left);
                format!(
                    "the animal was left alive at {left} of {full} health{}",
                    lowest.map_or(String::new(), |low| format!(", having healed from {low}"))
                )
            }
            _ => "the animal was left alive, its health not exposed".to_string(),
        };
        format!(
            "landed {n} blow{}, {total} damage {GUESS}: in its recoveries {}, outside them {}; {end}",
            s(n),
            damages(self.hits, true),
            damages(self.hits, false),
        )
    }

    fn safe_windows(&self) -> String {
        let mut each = Vec::new();
        for (name, of) in by_move(self.exchanges) {
            let all: Vec<Opening> = of
                .iter()
                .filter(|e| e.open_seen > 0)
                .map(|e| e.opening())
                .collect();
            if all.is_empty() {
                each.push(format!("{name}: no recovery seen"));
                continue;
            }
            let (n, recovery) = (all.len() as f32, of[0].recovery);
            let seen: i32 = all.iter().map(|o| o.seen).sum();
            let thrown: u32 = all.iter().map(|o| o.thrown).sum();
            let fits = self.blow.map_or("not read".to_string(), |b| {
                (recovery / b.length().max(1)).to_string()
            });
            each.push(format!(
                "{name}: recovery {recovery} f (seen {:.0} f, mean of {}), threw {:.1} and landed {:.1} a recovery, thrusts that fit {fits}",
                seen as f32 / n,
                all.len(),
                thrown as f32 / n,
                opening::mean(&all),
            ));
        }
        let ruler = match self.blow {
            Some(b) => format!(
                "a thrust is your {} at {} f ({} + {} + {}, the move table's; the blow you threw most in its moves {GUESS})",
                b.name,
                b.length(),
                b.startup,
                b.active,
                b.recovery
            ),
            None => "thrust length not read (you threw no blow in its moves)".to_string(),
        };
        format!("{}; {ruler}", each.join(" | "))
    }

    fn taken(&self) -> String {
        let hit: Vec<Exchange> = self
            .struck()
            .into_iter()
            .filter(|e| e.landed)
            .cloned()
            .collect();
        let falls = |of: &[&Exchange]| {
            let thrown = of.iter().filter(|e| e.fall.is_some()).count();
            let on_floor = |e: &&&Exchange| e.fall.is_some_and(|f| f.landed.is_some());
            (thrown, of.iter().filter(on_floor).count())
        };
        let mut out = format!("{} hit{} {GUESS}", hit.len(), s(hit.len()));
        let each: Vec<String> = by_move(&hit)
            .into_iter()
            .map(|(name, of)| {
                let each: Vec<String> = of.iter().map(|e| hurt(e)).collect();
                let (thrown, floored) = falls(&of);
                let fell = if thrown > 0 {
                    format!(" (thrown {thrown}, floored {floored})")
                } else {
                    String::new()
                };
                format!("{name} {}{fell}", each.join(", "))
            })
            .collect();
        if !each.is_empty() {
            write!(
                out,
                ", each in thousandths of your health: {}",
                each.join(" | ")
            )
            .unwrap();
        }
        let (thrown, floored) = falls(&hit.iter().collect::<Vec<_>>());
        write!(out, "; falls: thrown {thrown}, floored {floored}").unwrap();
        let early = self
            .exchanges
            .iter()
            .filter(|e| e.gap.is_none() && e.landed);
        let early = early.count();
        if early > 0 {
            write!(
                out,
                "; not counted: {early} windup{} that never struck while something else hurt you",
                s(early)
            )
            .unwrap();
        }
        out
    }

    fn length(&self) -> String {
        let from = self.exchanges.iter().map(|e| e.warn_frame).min();
        let last = self.exchanges.iter().map(|e| e.end_frame).max();
        // Felled by something else, this fight ended when it last moved at you.
        let by_it = self.exchanges.iter().any(|e| e.felled);
        let (to, what) = match (self.died, self.felled) {
            (Some(d), _) => (d, "its fall"),
            (None, Some(f)) if by_it => (f, "your fall"),
            (None, Some(_)) => (
                last.unwrap_or(0),
                "the end of its last move (something else felled you later)",
            ),
            (None, None) => (last.unwrap_or(0), "the end of its last move (neither fell)"),
        };
        format!(
            "{:.1} s from its first warning to {what}; tries at it in this run: {}",
            to.saturating_sub(from.unwrap_or(to)) as f32 / 60.0,
            self.tries
        )
    }

    /// The block: a heading and one line per column.
    pub fn text(&self) -> String {
        let columns = [
            ("1 dodges", self.dodges()),
            ("2 dodge window used", self.windows()),
            ("3 hits to kill", self.hits_needed()),
            ("4 safe hit windows", self.safe_windows()),
            ("5 hits taken", self.taken()),
            ("6 length", self.length()),
        ];
        let mut out = format!("{HEAD}: {}, try {}\n", self.name, self.attempt);
        for (head, line) in columns {
            writeln!(out, "  {head}: {line}").unwrap();
        }
        out
    }
}

/// What one blow took, in thousandths of the fighter's full health.
fn hurt(e: &Exchange) -> String {
    let lost = (e.hp_before - e.hp_after).max(0);
    let share = lost * 1000 / e.hp_full.max(1);
    let mut out = share.to_string();
    if e.hp_full != 1000 {
        write!(out, " ({lost} of {})", e.hp_full).unwrap();
    }
    if e.turned > 0 {
        write!(out, " (armour took {} more)", e.turned).unwrap();
    }
    if e.felled {
        out.push_str(" (all you had left: it felled you)");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warned(mv: &str, warn_frame: u32, startup: i32, recovery: i32) -> Exchange {
        Exchange {
            mv: mv.into(),
            warn_frame,
            startup,
            notice: startup,
            active: 10,
            recovery,
            open_seen: recovery,
            gap: Some(2.0),
            hp_before: 1000,
            hp_after: 1000,
            hp_full: 1000,
            end_frame: warn_frame + (startup + 10 + recovery) as u32,
            ..Exchange::default()
        }
    }

    const SPEAR: Blow = Blow {
        name: "spear",
        startup: 10,
        active: 3,
        recovery: 14,
    };

    fn row<'a>(exchanges: &'a [Exchange], hits: &'a [Hit]) -> Row<'a> {
        Row {
            name: "the quarry",
            attempt: 1,
            tries: 2,
            exchanges,
            hits,
            health: Some(433),
            left: Some(400),
            lowest: Some(400),
            died: None,
            felled: None,
            blow: Some(SPEAR),
        }
    }

    /// A charge dodged at 40 f and answered with two thrusts, then a stomp taken.
    fn two() -> ([Exchange; 2], [Hit; 3]) {
        let mut charge = warned("charge", 600, 66, 118);
        (charge.dodged, charge.dodges, charge.dodge_at) = (true, 1, Some(40));
        (charge.thrown, charge.blows[2]) = (3, (2, 30));
        let mut stomp = warned("stomp", 900, 42, 64);
        (stomp.landed, stomp.hp_after) = (true, 842);
        let hit = |in_recovery, damage| Hit {
            in_recovery,
            damage,
        };
        (
            [charge, stomp],
            [hit(true, 15), hit(true, 15), hit(false, 3)],
        )
    }

    #[test]
    fn two_warned_moves_one_dodged_one_taken_fill_all_six_columns() {
        let (ex, hits) = two();
        let text = row(&ex, &hits).text();
        let want = [
            "OBSERVED ROW (the fight sheet's columns; docs/context/creatures/fight-sheet.md): the quarry, try 1",
            "  1 dodges: faced 2 warned moves; avoided 1 of 2 [inferred]: 1 by your dodge, 0 off its mark, 0 by your guard, 0 by distance or place; taken 1: 1 in full, 0 with armour taking some; dodges made in its warned moves: 1",
            "  2 dodge window used: [inferred] charge: pressed 40 / 40 / 40 f after its warning (min / median / max over 1 of 1, 1 of them avoided); the move table allows 51 f (15 to 66 f: after a 15 f reaction, before its strike) | stomp: no dodge pressed in 1; the move table allows 27 f (15 to 42 f: after a 15 f reaction, before its strike)",
            "  3 hits to kill: landed 3 blows, 33 damage [inferred]: in its recoveries 2 (2 x 15), outside them 1 (1 x 3); the animal was left alive at 400 of 433 health",
            "  4 safe hit windows: charge: recovery 118 f (seen 118 f, mean of 1), threw 3.0 and landed 2.0 a recovery, thrusts that fit 4 | stomp: recovery 64 f (seen 64 f, mean of 1), threw 0.0 and landed 0.0 a recovery, thrusts that fit 2; a thrust is your spear at 27 f (10 + 3 + 14, the move table's; the blow you threw most in its moves [inferred])",
            "  5 hits taken: 1 hit [inferred], each in thousandths of your health: stomp 158; falls: thrown 0, floored 0",
            "  6 length: 6.9 s from its first warning to the end of its last move (neither fell); tries at it in this run: 2",
        ];
        for (got, want) in text.lines().zip(want) {
            assert_eq!(got, want);
        }
        assert_eq!(text.lines().count(), want.len());
    }

    #[test]
    fn a_fall_ends_the_length_and_a_lighter_class_reads_in_thousandths() {
        let (mut ex, hits) = two();
        let mut healed = row(&ex, &hits);
        healed.left = Some(433);
        assert!(
            healed
                .text()
                .contains("left alive at 433 of 433 health, having healed from 400")
        );
        (ex[1].hp_full, ex[1].hp_before, ex[1].hp_after) = (750, 150, 0);
        ex[1].felled = true;
        let mut r = row(&ex, &hits);
        r.felled = Some(960);
        let text = r.text();
        assert!(
            text.contains("stomp 200 (150 of 750) (all you had left: it felled you)"),
            "{text}"
        );
        assert!(text.contains("6.0 s from its first warning to your fall"));
        ex[1].felled = false;
        let mut r = row(&ex, &hits);
        r.felled = Some(9000);
        assert!(
            r.text().contains(
                "6.9 s from its first warning to the end of its last move (something else"
            )
        );
        r.died = Some(1200);
        assert!(r.text().contains("the animal fell (433 health at full)"));
        assert!(
            r.text()
                .contains("10.0 s from its first warning to its fall")
        );
    }

    #[test]
    fn what_was_not_seen_is_said_and_not_filled_in() {
        let (mut ex, _) = two();
        // A feint: it never struck, and something else hurt the fighter.
        ex[1].gap = None;
        ex[1].open_seen = 0;
        let mut r = row(&ex, &[]);
        (r.blow, r.health) = (None, None);
        let text = r.text();
        assert!(text.contains("1 of which never struck (ended in the windup); avoided 1 of 1"));
        assert!(text.contains("taken 0:") && text.contains("0 hits [inferred]; falls"));
        assert!(text.contains("not counted: 1 windup that never struck"));
        assert!(text.contains("stomp: no recovery seen"));
        assert!(text.contains("thrusts that fit not read") && text.contains("length not read"));
        assert!(text.contains("landed 0 blows, 0 damage [inferred]: in its recoveries 0,"));
        assert!(text.contains("left alive, its health not exposed"));
    }

    #[test]
    fn the_median_of_an_even_count_is_between_the_middle_two() {
        assert_eq!(median(&[10, 20, 31, 90]), 25.5);
        assert_eq!(median(&[10, 20, 90]), 20.0);
    }
}
