//! The pictures `eye` writes carry no names: the game's screen names no
//! creature and no place, so a picture that named one kind of thing and not
//! the other would point at it (blind walks, 2026-12-17).

use play::Session;

#[test]
fn the_eye_writes_no_name_on_a_creature() {
    let dir = std::env::temp_dir().join(format!("play-unnamed-{}", std::process::id()));
    let mut s = Session::new();
    s.set_shots(&dir);
    s.run("start gnawers champion");
    s.run("look 90 0");
    s.run("step 20");
    let r = s.run("eye 320x180");
    let path = r
        .lines()
        .find_map(|l| l.strip_prefix("eye: "))
        .unwrap_or_else(|| panic!("no eye line: {r}"));
    let got = std::fs::read(path).expect("the picture was written");
    let draw = |names: bool| {
        let mut opts = eye::Options::new(320, 180);
        opts.look = Some(eye::Look::of(sim::Input::looking_at(0, 16384, 0)));
        opts.names = names;
        opts.distant = eye::distant(s.world(), s.meadow());
        let img = eye::draw_with(s.world(), 0, &opts);
        (img.to_png(), img.labels.len())
    };
    let (named, labels) = draw(true);
    assert!(
        labels > 0,
        "the creatures are in view, so a named picture has labels"
    );
    assert_ne!(got, named, "the picture carries labels");
    let bare = draw(false).0;
    if got != bare {
        std::fs::write(dir.join("bare.png"), &bare).unwrap();
        panic!("differs: {path} vs {}", dir.join("bare.png").display());
    }
}
