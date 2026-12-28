//! **The reader's vocabulary**, parsed from `crates/tell/data/feel.txt`:
//! the four target profiles and the feel words with the causes that can be
//! measured, from section A of `docs/design/feel-and-engagement.md`.
//!
//! The file is a hypothesis, to be corrected against the owner's own ratings,
//! and nothing in code reads a number out of it: the whole is handed to the
//! reader as text, the named profile first, because a word like "heavy" is
//! praise in one profile and a fault in another.

/// The file, as shipped.
pub const FILE: &str = include_str!("../data/feel.txt");

/// A target feel: what it promises and what is a fault inside it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profile {
    pub name: String,
    /// The short key `--profile` takes.
    pub key: String,
    pub promises: String,
    pub levers: String,
    pub example: String,
    pub faults: Vec<String>,
}

/// A feel word with its measurable cause.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Word {
    pub name: String,
    pub property: String,
    pub cause: String,
    pub trust: String,
    /// What it is inside each profile, by key: (key, reading).
    pub reads: Vec<(String, String)>,
    /// The named measures that may be attached to it as numbers.
    pub measures: Vec<String>,
}

/// A number the owner asked to be able to attach in addition to the
/// qualitative words (seconds lost per failure, frame-perfect tricks,
/// tedious sections). It is named here; the tool computes it elsewhere, and
/// the reader never works one out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Measure {
    pub name: String,
    pub property: String,
    pub unit: String,
    pub trust: String,
    pub status: String,
}

/// The whole vocabulary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feel {
    pub profiles: Vec<Profile>,
    pub words: Vec<Word>,
    pub measures: Vec<Measure>,
}

impl Feel {
    /// Parse a file: blocks divided by blank lines, `key: value` lines,
    /// comments with `#`.
    pub fn parse(text: &str) -> Result<Feel, String> {
        let mut feel = Feel::default();
        let mut block: Vec<(usize, &str, &str)> = Vec::new();
        let mut blocks: Vec<Vec<(usize, &str, &str)>> = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            if line.is_empty() {
                if !block.is_empty() {
                    blocks.push(std::mem::take(&mut block));
                }
                continue;
            }
            let (k, v) = line
                .split_once(':')
                .ok_or_else(|| format!("feel.txt line {}: no `key: value` in {line:?}", n + 1))?;
            block.push((n + 1, k.trim(), v.trim()));
        }
        if !block.is_empty() {
            blocks.push(block);
        }
        for b in blocks {
            let (line, first, name) = b[0];
            match first {
                "profile" => {
                    let mut p = Profile {
                        name: name.to_string(),
                        ..Profile::default()
                    };
                    for (l, k, v) in &b[1..] {
                        match *k {
                            "key" => p.key = v.to_string(),
                            "promises" => p.promises = v.to_string(),
                            "levers" => p.levers = v.to_string(),
                            "example" => p.example = v.to_string(),
                            "fault" => p.faults.push(v.to_string()),
                            other => {
                                return Err(format!(
                                    "feel.txt line {l}: a profile has no {other:?}"
                                ));
                            }
                        }
                    }
                    if p.key.is_empty() || p.promises.is_empty() {
                        return Err(format!(
                            "feel.txt line {line}: profile {name:?} needs a key and what it promises"
                        ));
                    }
                    feel.profiles.push(p);
                }
                "word" => {
                    let mut w = Word {
                        name: name.to_string(),
                        ..Word::default()
                    };
                    for (l, k, v) in &b[1..] {
                        match *k {
                            "property" => w.property = v.to_string(),
                            "cause" => w.cause = v.to_string(),
                            "trust" => w.trust = v.to_string(),
                            "measure" => w.measures.push(v.to_string()),
                            "reads" => {
                                let (key, what) = v.split_once('=').ok_or_else(|| {
                                    format!("feel.txt line {l}: `reads: key = reading`")
                                })?;
                                w.reads
                                    .push((key.trim().to_string(), what.trim().to_string()));
                            }
                            other => {
                                return Err(format!("feel.txt line {l}: a word has no {other:?}"));
                            }
                        }
                    }
                    if w.cause.is_empty() {
                        return Err(format!("feel.txt line {line}: word {name:?} has no cause"));
                    }
                    feel.words.push(w);
                }
                "measure" => {
                    let mut m = Measure {
                        name: name.to_string(),
                        ..Measure::default()
                    };
                    for (l, k, v) in &b[1..] {
                        match *k {
                            "property" => m.property = v.to_string(),
                            "unit" => m.unit = v.to_string(),
                            "trust" => m.trust = v.to_string(),
                            "status" => m.status = v.to_string(),
                            other => {
                                return Err(format!(
                                    "feel.txt line {l}: a measure has no {other:?}"
                                ));
                            }
                        }
                    }
                    if m.property.is_empty() || m.unit.is_empty() {
                        return Err(format!(
                            "feel.txt line {line}: measure {name:?} needs what it counts and its unit"
                        ));
                    }
                    feel.measures.push(m);
                }
                other => {
                    return Err(format!(
                        "feel.txt line {line}: a block starts with profile, word or measure, not {other:?}"
                    ));
                }
            }
        }
        for w in &feel.words {
            for (key, _) in &w.reads {
                if !feel.profiles.iter().any(|p| &p.key == key) {
                    return Err(format!(
                        "feel.txt: word {:?} reads under unknown profile {key:?}",
                        w.name
                    ));
                }
            }
        }
        for w in &feel.words {
            for m in &w.measures {
                if !feel.measures.iter().any(|x| &x.name == m) {
                    return Err(format!(
                        "feel.txt: word {:?} names an unknown measure {m:?}",
                        w.name
                    ));
                }
            }
        }
        Ok(feel)
    }

    /// The shipped file, parsed.
    pub fn shipped() -> Feel {
        Feel::parse(FILE).expect("data/feel.txt parses (a test holds it)")
    }

    /// A profile by its key or its name (any case, or the start of it).
    pub fn profile(&self, wanted: &str) -> Option<&Profile> {
        let w = wanted.trim().to_lowercase();
        self.profiles
            .iter()
            .find(|p| p.key == w || p.name.to_lowercase() == w)
            .or_else(|| {
                self.profiles
                    .iter()
                    .find(|p| p.name.to_lowercase().starts_with(&w))
            })
    }

    /// The keys, for a message.
    pub fn keys(&self) -> Vec<&str> {
        self.profiles.iter().map(|p| p.key.as_str()).collect()
    }

    /// **The text the reader is given**: the target profile first (what it
    /// promises, its levers, what counts as a fault inside it), then every
    /// word with its cause and what it is under that profile. With no
    /// profile, the four are listed side by side and the words carry every
    /// reading.
    pub fn section(&self, profile: Option<&str>) -> Result<String, String> {
        let mut out = String::from(
            "This vocabulary is a hypothesis, to be corrected against the owner's ratings. \
Judge the intent's words by the measured cause, never by the word.\n\n",
        );
        let chosen = match profile {
            Some(name) => Some(self.profile(name).ok_or_else(|| {
                format!(
                    "no profile {name:?} (the keys are {})",
                    self.keys().join(", ")
                )
            })?),
            None => None,
        };
        match chosen {
            Some(p) => {
                out += &format!(
                    "TARGET PROFILE (read this first; every word below is read under it): {}\n",
                    p.name
                );
                out += &profile_lines(p);
                out += "A word such as heavy is praise in one profile and a fault in another; under this profile it is read as marked.\n";
            }
            None => {
                out += "PROFILES (none was named: say which one the intent is aiming at before judging):\n";
                for p in &self.profiles {
                    out += &format!("- {}\n", p.name);
                    out += &profile_lines(p);
                }
            }
        }
        out += "\nWORDS, each with what measures it:\n";
        for w in &self.words {
            out += &format!(
                "- {}: {} Measured by: {} [{}]",
                w.name, w.property, w.cause, w.trust
            );
            match chosen {
                Some(p) => {
                    if let Some((_, r)) = w.reads.iter().find(|(k, _)| *k == p.key) {
                        out += &format!(" Under {}: {r}.", p.name);
                    }
                }
                None => {
                    for (k, r) in &w.reads {
                        out += &format!(" Under {k}: {r}.");
                    }
                }
            }
            if !w.measures.is_empty() {
                out += &format!(" Numbers that go with it: {}.", w.measures.join("; "));
            }
            out.push('\n');
        }
        out += "\nNAMED MEASURES (a number may be attached in addition to the words above; quote one \
only where the narration gives it, never work one out, and where it gives none say that the narration does not say):\n";
        for m in &self.measures {
            out += &format!(
                "- {}: {} Unit: {}. [{}] {}.\n",
                m.name, m.property, m.unit, m.trust, m.status
            );
        }
        Ok(out)
    }
}

fn profile_lines(p: &Profile) -> String {
    let mut out = format!(
        "  It promises: {}\n  Its levers: {}\n",
        p.promises, p.levers
    );
    if !p.example.is_empty() {
        out += &format!("  Example: {}\n", p.example);
    }
    for f in &p.faults {
        out += &format!("  A fault inside it: {f}\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_parses_with_four_profiles_and_split_words() {
        let f = Feel::shipped();
        assert_eq!(f.profiles.len(), 4);
        for want in [
            "floaty (imposed)",
            "floaty (chosen)",
            "boring (mastered)",
            "boring (opaque)",
            "fair",
            "punishing",
            "frustrating (unfair)",
            "frustrating (re-proving)",
            "basic (teaching)",
            "basic (stale)",
        ] {
            assert!(f.words.iter().any(|w| w.name == want), "{want}");
        }
        assert!(f.words.len() >= 45);
        // Words the revised page added.
        for want in [
            "expressive (of a control)",
            "cramped / trivial (of spacing)",
            "blurred",
            "too easy",
            "burned out",
            "dead (of a stretch)",
        ] {
            assert!(f.words.iter().any(|w| w.name == want), "{want}");
        }
    }

    #[test]
    fn the_numbers_the_owner_asked_for_are_named_measures_on_the_axes() {
        let f = Feel::shipped();
        for want in ["seconds lost per failure", "frame-perfect tricks"] {
            let m = f.measures.iter().find(|m| m.name == want).expect(want);
            assert!(m.status.contains("computed by tell fair"), "{want}");
        }
        let m = f
            .measures
            .iter()
            .find(|m| m.name == "tedious section seconds")
            .unwrap();
        assert!(
            m.status.contains("not computed"),
            "the tool does not compute it yet"
        );
        let word = |n: &str| f.words.iter().find(|w| w.name == n).unwrap();
        assert!(
            word("punishing")
                .measures
                .contains(&"seconds lost per failure".to_string())
        );
        assert!(
            word("demanding")
                .measures
                .contains(&"frame-perfect tricks".to_string())
        );
        assert!(
            word("monotonous")
                .measures
                .contains(&"tedious section seconds".to_string())
        );
        let t = f.section(Some("exact")).unwrap();
        assert!(
            t.contains("NAMED MEASURES")
                && t.contains("Numbers that go with it: seconds lost per failure")
        );
        assert!(
            Feel::parse("word: x\ncause: y\nmeasure: nothing\n")
                .unwrap_err()
                .contains("unknown measure")
        );
    }

    #[test]
    fn a_figure_the_page_could_not_read_is_not_given_as_one() {
        let f = Feel::shipped();
        let sluggish = f.words.iter().find(|w| w.name == "sluggish").unwrap();
        assert!(sluggish.cause.contains("withdrawn"));
        let precise = f.words.iter().find(|w| w.name == "precise").unwrap();
        assert!(!precise.cause.contains("60%") && !precise.cause.contains("95%"));
        // The profile no longer prints the window sizes the page dropped.
        let kind = f.profile("kind").unwrap();
        assert!(!kind.levers.contains("3 to 6"));
    }

    #[test]
    fn the_file_says_it_is_a_hypothesis_at_its_top() {
        assert!(FILE.lines().next().unwrap().contains("HYPOTHESIS"));
    }

    #[test]
    fn a_bad_line_is_named() {
        assert!(Feel::parse("word heavy\n").unwrap_err().contains("line 1"));
        assert!(
            Feel::parse("word: x\ncause: y\nreads: nobody = praise\n")
                .unwrap_err()
                .contains("unknown profile")
        );
    }

    #[test]
    fn the_named_profile_comes_first_and_heavy_reads_differently_in_each() {
        let f = Feel::shipped();
        let heavy = f.section(Some("heavy")).unwrap();
        let fluid = f.section(Some("fluid")).unwrap();
        assert!(heavy.find("TARGET PROFILE").unwrap() < heavy.find("WORDS").unwrap());
        assert!(heavy.contains("TARGET PROFILE (read this first; every word below is read under it): heavy and committed"));
        assert!(
            heavy.contains("heavy, weighty:")
                && heavy.contains("Under heavy and committed: praise.")
        );
        assert!(
            fluid.contains("Under fluid and responsive: fault when it comes from a long recovery")
        );
        assert!(
            f.section(Some("nonsense"))
                .unwrap_err()
                .contains("heavy, fluid, kind, exact")
        );
        // Unnamed: all four are listed.
        let all = f.section(None).unwrap();
        assert!(all.contains("PROFILES (none was named"));
        assert!(all.contains("exact controls"));
    }
}
