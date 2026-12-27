//! **What the snapshot's table says of a field is what is done with it.**
//!
//! `state/fields.rs` lists every field of every record in the snapshot and
//! whether it is compared between two machines and moved with the map's
//! origin; the compiler refuses a field that is not listed. This holds the
//! other half: a field listed as compared is written into the checksum, one
//! listed as moved is moved by `World::shift`, and one listed as neither is
//! in neither. It reads the source, so it checks that a field is spoken of
//! there, not that it is spoken of correctly.

const FIELDS: &str = include_str!("../src/state/fields.rs");
const STATE: &str = include_str!("../src/state.rs");
const KEEP: &str = include_str!("../src/keep.rs");
const OPEN: &str = include_str!("../src/valley/open.rs");

/// A function's text, from its name to the brace that closes it.
fn body<'a>(source: &'a str, named: &str) -> &'a str {
    let from = source.find(named).unwrap_or_else(|| panic!("no `{named}`"));
    let text = &source[from..];
    let mut depth = 0;
    for (at, c) in text.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return &text[..=at];
                }
            }
            _ => {}
        }
    }
    panic!("`{named}` never closes")
}

/// Whether `text` says `.field`, and not only a longer name that starts so.
fn speaks_of(text: &str, field: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    text.split('.').skip(1).any(|t| {
        t.strip_prefix(field)
            .is_some_and(|rest| !rest.starts_with(word))
    })
}

/// Each record's groups: its name, a group's name, the fields in it.
fn table() -> Vec<(&'static str, &'static str, Vec<&'static str>)> {
    let mut out = Vec::new();
    for record in FIELDS.split("\nfields!(").skip(1) {
        let (name, rest) = record.split_once(" {").expect("a record's name");
        let name = name.rsplit("::").next().unwrap();
        let mut group = "";
        for line in rest.lines().map(str::trim) {
            if line.starts_with("//") {
                continue;
            }
            if line == "});" {
                break;
            }
            if let Some(g) = line.strip_suffix(':') {
                group = g;
                out.push((name, group, Vec::new()));
                continue;
            }
            assert!(line.is_empty() || !group.is_empty(), "{name}: {line}");
            if let Some(last) = out.last_mut() {
                last.2.extend(line.trim_end_matches(';').split_whitespace());
            }
        }
    }
    out
}

#[test]
fn a_field_is_compared_and_moved_as_its_table_says() {
    let table = table();
    assert_eq!(table.iter().filter(|(_, g, _)| *g == "compared").count(), 9);
    let shift = body(OPEN, "pub fn shift(");
    let mut wrong = Vec::new();
    for (record, group, fields) in &table {
        let (hashed, moved): (Vec<&str>, &str) = match *record {
            "World" => (
                vec![body(STATE, "fn digest("), body(KEEP, "fn hash_keep(")],
                shift,
            ),
            "Player" => (
                vec![body(STATE, "\nfn hash_player(")],
                body(OPEN, "fn shift_player("),
            ),
            "Effect" => (vec![body(STATE, "\nfn hash_effect(")], shift),
            "FireBolt" => (vec![body(STATE, "\nfn hash_bolt(")], shift),
            "Shard" => (vec![body(STATE, "\nfn hash_shard(")], shift),
            "Gust" => (vec![body(STATE, "\nfn hash_gust(")], shift),
            "Monster" => (vec![body(STATE, "\nfn hash_monster(")], shift),
            "Critter" => (vec![body(STATE, "\nfn hash_critter(")], shift),
            "Pack" => (vec![body(STATE, "\nfn hash_pack(")], shift),
            other => panic!("say where a `{other}` is compared and moved"),
        };
        let (says_compared, says_moved) = match *group {
            "compared_and_moved" => (true, true),
            "compared" => (true, false),
            "not_compared" => (false, false),
            other => panic!("no such group as `{other}`"),
        };
        for field in fields {
            // Two are compared through a function that reads them.
            let as_written = match (*record, *field) {
                ("Monster", "breaks") => "part_health",
                ("World", "morphs") => "hash_morphs",
                (_, field) => field,
            };
            if hashed.iter().any(|h| speaks_of(h, as_written)) != says_compared {
                wrong.push(format!(
                    "{record}.{field}: listed `{group}`, checksum disagrees"
                ));
            }
            // `shift` moves every record in one function, so a field that
            // stays cannot be told there from another record's of its name.
            if speaks_of(moved, field) != says_moved && (says_moved || *record == "Player") {
                wrong.push(format!(
                    "{record}.{field}: listed `{group}`, `shift` disagrees"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
