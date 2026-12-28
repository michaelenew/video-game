//! `rig/reader-prompt.md` shows the prompt the program prints: they agree.

fn blocks() -> Vec<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../rig/reader-prompt.md");
    let page = std::fs::read_to_string(path).expect("rig/reader-prompt.md");
    page.split("```text\n")
        .skip(1)
        .filter_map(|rest| rest.split("```").next().map(str::to_string))
        .collect()
}

#[test]
fn the_rig_page_holds_both_ranking_templates() {
    let b = blocks();
    assert_eq!(
        b.get(1).map(|s| s.trim()),
        Some(tell::reader::COMPARE_TEMPLATE.trim())
    );
    assert_eq!(
        b.get(2).map(|s| s.trim()),
        Some(tell::reader::COMPARE_INTENT_TEMPLATE.trim())
    );
}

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
