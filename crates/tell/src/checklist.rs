//! **The checklists of section D**, parsed from `crates/tell/data/checklists.txt`:
//! per moment, per course, per fight, per attack and per body, and for
//! the moments between actions, each line a
//! question for the reader and what ranks higher. They rank two narrations
//! against each other and give no total and no score.

/// The file, as shipped.
pub const FILE: &str = include_str!("../data/checklists.txt");

/// The kinds, in the order the file holds them.
pub const KINDS: [&str; 6] = ["moment", "course", "fight", "attack", "body", "between"];

/// One line of a checklist.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// A floor line holds under every profile.
    pub floor: bool,
    pub question: String,
    pub ranks: String,
}

/// The checklist for a kind of narration, as numbered lines of text.
pub fn text_for(kind: &str) -> Result<String, String> {
    let items = items(FILE, kind)?;
    let mut out = String::new();
    for (i, it) in items.iter().enumerate() {
        out += &format!(
            "{}. {}{} What ranks higher: {}\n",
            i + 1,
            if it.floor { "[FLOOR] " } else { "" },
            it.question,
            it.ranks
        );
    }
    Ok(out)
}

/// The items of one kind in a file.
pub fn items(file: &str, kind: &str) -> Result<Vec<Item>, String> {
    let mut found = false;
    let mut out = Vec::new();
    for (n, line) in file.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            found = found || name == kind;
            if found && name != kind {
                break;
            }
            continue;
        }
        if !found {
            continue;
        }
        let mut f = line.splitn(3, '|').map(str::trim);
        let (floor, question, ranks) = (f.next(), f.next(), f.next());
        match (floor, question, ranks) {
            (Some(fl), Some(q), Some(r)) if fl == "floor" || fl == "-" => out.push(Item {
                floor: fl == "floor",
                question: q.to_string(),
                ranks: r.to_string(),
            }),
            _ => {
                return Err(format!(
                    "checklists.txt line {}: `floor-or-dash | question | ranks` in {line:?}",
                    n + 1
                ));
            }
        }
    }
    if !found {
        return Err(format!(
            "no checklist for {kind:?} (the kinds are {})",
            KINDS.join(", ")
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_the_lines_the_report_gives_it() {
        let want = [
            ("moment", 11, 2),
            ("course", 14, 1),
            ("fight", 15, 1),
            ("attack", 11, 2),
            ("body", 11, 1),
            ("between", 9, 0),
        ];
        for (kind, n, floors) in want {
            let it = items(FILE, kind).unwrap();
            assert_eq!(it.len(), n, "{kind}");
            assert_eq!(it.iter().filter(|i| i.floor).count(), floors, "{kind}");
        }
        assert!(items(FILE, "dance").unwrap_err().contains("no checklist"));
    }

    #[test]
    fn a_checklist_prints_numbered_with_its_floors_marked() {
        let t = text_for("attack").unwrap();
        assert!(t.starts_with("1. [FLOOR] Could a player"));
        assert!(t.contains("10. If there is a sound cue"));
        assert!(t.contains("11. Did the creature respond to the player's button"));
    }

    #[test]
    fn the_attack_floor_carries_only_read_figures_and_the_between_kind_has_no_floor() {
        let a = items(FILE, "attack").unwrap();
        // Zhang's floor, Platinum's second and West's range are [read]; the
        // old quarter-second and 0.6 s were [excerpt] and are gone.
        assert!(a[0].ranks.contains("340 ms") && a[0].ranks.contains("[read]"));
        assert!(!a[0].ranks.contains("0.6 s"));
        let b = items(FILE, "between").unwrap();
        assert!(b.iter().all(|i| !i.floor));
        assert!(b.iter().any(|i| i.question.contains("stand still")));
        assert!(
            b.iter()
                .any(|i| i.question.contains("time between demands"))
        );
    }

    #[test]
    fn no_score_is_asked_for_anywhere_in_the_file() {
        assert!(!FILE.to_lowercase().contains("total score"));
    }
}
