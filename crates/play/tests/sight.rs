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
