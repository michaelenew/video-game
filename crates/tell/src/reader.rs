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
        assert!(p.contains("engaging or lackluster"));
        assert!(!p.contains("{intent}") && !p.contains("{narration}"));
        assert!(!p.contains("{checklist}") && !p.contains("FEEL WORDS"));
    }

    #[test]
    fn a_checklist_goes_above_the_intent() {
        let p = prompt_with("Heavy.", "Told.", Some("heavy: freeze frames"));
        let (list, intent) = (p.find("FEEL WORDS"), p.find("INTENT\n"));
        assert!(list.is_some() && list < intent);
        assert!(p.contains("heavy: freeze frames"));
    }
}
