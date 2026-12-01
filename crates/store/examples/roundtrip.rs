//! Loads the library in `<folder>/PickerHub` the way the app does and saves it again.
//! Reads and writes a fixture through the same store as the desktop application.
fn main() {
    let folder = std::path::PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("usage: roundtrip <data root>"),
    )
    .join("PickerHub");
    let mut store = pickerhub_store::Store::open(folder).expect("open");
    let w = store.load().expect("load");
    store.save(&w).expect("save");
    println!(
        "saved {} palettes, {} history entries",
        w.palettes.len(),
        w.history.len()
    );
}
