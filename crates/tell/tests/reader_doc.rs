//! `rig/reader-prompt.md` shows the prompt the program prints: they agree.

#[test]
fn the_rig_page_holds_the_template() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rig/reader-prompt.md");
    let page = std::fs::read_to_string(path).expect("rig/reader-prompt.md");
    let block = page
        .split("```text\n")
        .nth(1)
        .and_then(|rest| rest.split("```").next())
        .expect("a text block");
    assert_eq!(block.trim(), tell::reader::TEMPLATE.trim());
}
