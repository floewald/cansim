mod build_provenance;
fn main() {
    let root =
        std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../..");
    build_provenance::emit(&root);
    tauri_build::build()
}
