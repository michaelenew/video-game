//! Write `crates/look/src/brood_coats.rs` from `look::brood::work_out_coats`.
//!
//! ```text
//! cargo run -p look --example bake_coats
//! ```

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/brood_coats.rs");
    std::fs::write(path, look::brood::baked_coats())
        .unwrap_or_else(|e| panic!("could not write {path}: {e}"));
}
