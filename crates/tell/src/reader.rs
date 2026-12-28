//! **The reader's prompt**: the exact words a cheap model is given, with only
//! two texts under them (the intended feel, and the narration).
//!
//! The reader has no tools and has not seen the game. It is asked two things:
//! where the narration differs from the feel that was meant, and whether the
//! scene as told is engaging or lackluster, and at which beat it goes slack.
//! The same template is in `rig/reader-prompt.md`, with how to run it; a test
//! holds the two together.

/// The template. `{intent}` and `{narration}` are replaced.
pub const TEMPLATE: &str = "\
You are the reader of a game scene. You have not seen the game, and you have no tools. \
You have only two texts: INTENT, the feel the designer meant, and NARRATION, a scene \
written by a program from a recorded play, with every claim measured. Judge only from \
those two texts. Do not guess at anything that is not in them.

Where a question has one right answer, say it plainly in the fixed format asked for, with no hedging: \
another reader given the same texts must be able to give the same answer. Where the narration itself says that \
a split in reading is intended, there is more than one right answer on purpose: say that the narration intends \
the split, and name the readings.

Answer in exactly two parts.

PART A. In under five lines, say where the narration differs from the intended feel. \
Quote the measured thing that differs (a distance, a size on the screen, a time) and say \
what the intent wanted in its place. If it does not differ, say so in one line.

PART B. Is the scene as told engaging or lackluster? Answer with one word, then name the \
beat where it goes slack, by the time it is told at (for example \"at 7.2 s\") and in a \
few words why. If it never goes slack, say so.

{checklist}INTENT
------
{intent}

NARRATION
---------
{narration}
";

/// **The ranking prompt for two narrations of the same kind.** `{profile}`,
/// `{kind}`, `{checklist}`, `{a}` and `{b}` are replaced. It asks for
/// answers per line and a ranking by lines, and it forbids a total and a
/// score: the published evidence supports comparing, not an absolute verdict
/// on enjoyment (feel-and-engagement section D).
pub const COMPARE_TEMPLATE: &str = "\
You are the reader of two narrations of the same kind of game scene. You have not seen the game, \
and you have no tools. Each narration was written by a program from a recorded play, with every \
claim measured. Judge only from the texts below. Do not guess at anything that is not in them.

Where a question has one right answer, say it plainly in the fixed format asked for, with no hedging: \
another reader given the same texts must be able to give the same answer. Where the narration itself says that \
a split in reading is intended, there is more than one right answer on purpose: say that the narration intends \
the split, and name the readings.

The narrations are of one kind: {kind}. The target feel is given first, because several lines \
reverse between profiles. Judge both narrations under that feel.

{profile}\
For EACH line of the checklist, answer for narration A and for narration B with exactly one of: \
yes, partly, no, the narration does not say. Quote the measured thing that decides it. A line \
marked [FLOOR] holds under every profile: a narration that fails one ranks below one that passes \
it, whatever else is true. \"The narration does not say\" is a finding about the narration tool, \
not a no: report those lines together, separately.

Then answer, in this order:
1. Which narration is ahead on which lines (by number). Do not add up a total. Do not give a score.
2. The two or three lines that separate them most, with the quoted figures.
3. Is each scene as told engaging or lackluster? One word each, then the beat where it goes slack, \
by the time it is told at (for example \"at 7.2 s\"), and in a few words why. If it never goes slack, say so.

CHECKLIST ({kind})
------------------
{checklist}
NARRATION A
-----------
{a}

NARRATION B
-----------
{b}
";

/// **The ranking prompt for one narration against the intended feel.**
/// `{profile}`, `{kind}`, `{checklist}`, `{intent}` and `{a}` are replaced.
pub const COMPARE_INTENT_TEMPLATE: &str = "\
You are the reader of a game scene. You have not seen the game, and you have no tools. You have \
the INTENT, the feel the designer meant, and one narration of kind {kind}, written by a program \
from a recorded play, with every claim measured. Judge only from those texts. Do not guess at \
anything that is not in them.

Where a question has one right answer, say it plainly in the fixed format asked for, with no hedging: \
another reader given the same texts must be able to give the same answer. Where the narration itself says that \
a split in reading is intended, there is more than one right answer on purpose: say that the narration intends \
the split, and name the readings.

The target feel is given first, because several lines reverse between profiles.

{profile}\
For EACH line of the checklist, answer for the narration with exactly one of: yes, partly, no, the \
narration does not say. Quote the measured thing that decides it, and say whether the INTENT asks \
for that answer. A line marked [FLOOR] holds under every profile. \"The narration does not say\" \
is a finding about the narration tool, not a no: report those lines together, separately.

Then answer, in this order:
1. Which lines the narration meets the INTENT on, and which it does not (by number). Do not add up \
a total. Do not give a score.
2. The two or three lines where it differs from the INTENT most, with the quoted figures.
3. Is the scene as told engaging or lackluster? One word, then the beat where it goes slack, by the \
time it is told at (for example \"at 7.2 s\"), and in a few words why. If it never goes slack, say so.

INTENT
------
{intent}

CHECKLIST ({kind})
------------------
{checklist}
NARRATION
---------
{a}
";

/// What fills `{profile}`: the vocabulary with the named profile first, or a
/// plain statement that none was named.
fn profile_block(profile: Option<&str>) -> Result<String, String> {
    Ok(match profile {
        Some(name) => format!(
            "{}\n",
            crate::feel::Feel::shipped().section(Some(name))?.trim_end()
        ),
        None => "No target profile was named: say which of heavy and committed, fluid and \
responsive, kind controls in a demanding world, or exact controls the narration is closest to, \
and judge under it.\n\n"
            .to_string(),
    })
}

/// **Rank two narrations** of one kind (`moment`, `course`, `fight`,
/// `attack`, `body`), under a profile if one is named.
pub fn compare(a: &str, b: &str, kind: &str, profile: Option<&str>) -> Result<String, String> {
    Ok(COMPARE_TEMPLATE
        .replace("{profile}", &profile_block(profile)?)
        .replace("{checklist}", &crate::checklist::text_for(kind)?)
        .replace("{kind}", kind)
        .replace("{a}", a.trim())
        .replace("{b}", b.trim()))
}

/// **Rank one narration against the intent.**
pub fn compare_to_intent(
    a: &str,
    intent: &str,
    kind: &str,
    profile: Option<&str>,
) -> Result<String, String> {
    Ok(COMPARE_INTENT_TEMPLATE
        .replace("{profile}", &profile_block(profile)?)
        .replace("{checklist}", &crate::checklist::text_for(kind)?)
        .replace("{kind}", kind)
        .replace("{intent}", intent.trim())
        .replace("{a}", a.trim()))
}

/// The prompt for these two texts.
pub fn prompt(intent: &str, narration: &str) -> String {
    prompt_with(intent, narration, None)
}

/// [`prompt`], with a checklist of feel words and the measurable cause of
/// each (a text that arrives later, `rig/reader-prompt.md`): it is put above
/// the intent, and the reader is told to use it. `None` leaves it out.
pub fn prompt_with(intent: &str, narration: &str, checklist: Option<&str>) -> String {
    let list = checklist.map_or(String::new(), |c| {
        format!(
            "FEEL WORDS\n----------\nEach feel word below is followed by what in the narration measures it. \
Use them to judge the intent's words against the narration's numbers.\n{}\n\n",
            c.trim()
        )
    });
    TEMPLATE
        .replace("{checklist}", &list)
        .replace("{intent}", intent.trim())
        .replace("{narration}", narration.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_carries_both_texts_and_both_questions() {
        let p = prompt("A heavy blow.\n", "At 1.0 s they struck target 1.\n");
        assert!(p.contains("A heavy blow."));
        assert!(p.contains("At 1.0 s they struck target 1."));
        assert!(p.contains("PART A") && p.contains("PART B"));
        assert!(p.contains("under five lines"));
        assert!(p.contains("one right answer, say it plainly"));
        assert!(p.contains("a split in reading is intended"));
        assert!(p.contains("engaging or lackluster"));
        assert!(!p.contains("{intent}") && !p.contains("{narration}"));
        assert!(!p.contains("{checklist}") && !p.contains("FEEL WORDS"));
    }

    #[test]
    fn a_comparison_has_both_texts_the_checklist_and_no_score() {
        let p = compare("Told A.", "Told B.", "attack", Some("heavy")).unwrap();
        assert!(p.find("TARGET PROFILE").unwrap() < p.find("CHECKLIST").unwrap());
        assert!(p.contains("Told A.") && p.contains("Told B."));
        assert!(p.contains("1. [FLOOR] Could a player"));
        assert!(p.contains("the narration does not say"));
        assert!(p.contains("Do not add up a total. Do not give a score."));
        assert!(p.contains("engaging or lackluster") && p.contains("goes slack"));
        assert!(p.contains("one right answer, say it plainly"));
        for left in ["{a}", "{b}", "{kind}", "{profile}", "{checklist}"] {
            assert!(!p.contains(left), "{left}");
        }
        let q = compare_to_intent("Told.", "Heavy.", "moment", None).unwrap();
        assert!(q.contains("No target profile was named") && q.contains("Heavy."));
        assert!(q.contains("one right answer, say it plainly"));
        assert!(compare("a", "b", "dance", None).is_err());
    }

    #[test]
    fn a_checklist_goes_above_the_intent() {
        let p = prompt_with("Heavy.", "Told.", Some("heavy: freeze frames"));
        let (list, intent) = (p.find("FEEL WORDS"), p.find("INTENT\n"));
        assert!(list.is_some() && list < intent);
        assert!(p.contains("heavy: freeze frames"));
    }
}
