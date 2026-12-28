//! The owner's rating sheet: ten stretches, each under 300 words, each to be rated; the
//! same sheet every time.

use tell::sheet;

#[test]
fn ten_stretches_each_under_300_words_each_with_its_rating_line() {
    let pieces = sheet::pieces().unwrap();
    assert_eq!(pieces.len(), 10);
    let text = sheet::render(&pieces);
    assert_eq!(text.matches("How did this feel (1 to 5): _").count(), 10);
    assert_eq!(text.matches("Why, in a few words: _").count(), 10);
    assert_eq!(text.matches("FOR THE RIG, not for rating").count(), 10);
    for (i, p) in pieces.iter().enumerate() {
        assert!(
            p.words > 0 && p.words < 300,
            "stretch {}: {} words",
            i + 1,
            p.words
        );
        assert_eq!(p.words, p.text.split_whitespace().count());
    }
    // two stand-ins, said so
    assert_eq!(text.matches("STAND-IN").count(), 4);
}

#[test]
fn the_sheet_is_the_same_every_time() {
    assert_eq!(sheet::sheet().unwrap(), sheet::sheet().unwrap());
}
