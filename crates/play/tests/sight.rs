//! `--sight picture`: replies that end time carry a picture, without names or
//! lures; without the flag nothing changes.

use play::Session;

fn dir(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("play-sight-{name}-{}", std::process::id()))
}

fn eye_path(reply: &str) -> std::path::PathBuf {
    let l = reply
        .lines()
        .find(|l| l.starts_with("eye: "))
        .unwrap_or_else(|| panic!("no eye line: {reply}"));
    std::path::PathBuf::from(&l[5..])
}

#[test]
fn start_step_and_obs_carry_a_picture() {
    let mut s = Session::new();
    s.set_shots(dir("a"));
    s.set_picture(true);
    for scn in ["underfall", "underfall_walk"] {
        let r = s.run(&format!("start {scn} champion"));
        assert!(eye_path(&r).exists(), "{r}");
        assert!(!r.to_lowercase().contains("lure"), "{r}");
        let r = s.run("step 1s");
        assert!(eye_path(&r).exists(), "{r}");
        assert!(!r.to_lowercase().contains("lure"), "{r}");
        let r = s.run("obs");
        assert_eq!(r.matches("eye: ").count(), 1, "{r}");
        assert!(eye_path(&r).exists());
    }
}

#[test]
fn without_the_flag_no_picture() {
    let mut s = Session::new();
    s.set_shots(dir("b"));
    let r = s.run("start underfall champion");
    let r2 = s.run("step 1s");
    assert!(!r.contains("eye:") && !r2.contains("eye:"), "{r} {r2}");
}

/// `--sight both` (main.rs: a picture and the scene words): every reply that
/// carries a picture also says what fills the view; no names, no lures.
#[test]
fn both_carries_picture_and_scene_words() {
    let mut s = Session::new();
    s.set_shots(dir("c"));
    s.set_picture(true);
    s.set_scene_words(true);
    for scn in ["underfall", "underfall_walk"] {
        let mut replies = vec![s.run(&format!("start {scn} champion"))];
        replies.push(s.run("step 1s"));
        replies.push(s.run("obs"));
        for r in replies {
            assert!(eye_path(&r).exists(), "{r}");
            assert_eq!(r.matches("view fills with:").count(), 1, "{r}");
            let l = r.to_lowercase();
            assert!(!l.contains("lure"), "{r}");
            let words = l.split("view fills with:").nth(1).unwrap_or("");
            let words = words.split("\nt=").next().unwrap_or("");
            for banned in ["brackenmaw", "column", "plunge", "stem", "fall"] {
                assert!(!words.contains(banned), "{banned}: {r}");
            }
        }
    }
}
