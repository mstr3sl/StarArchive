fn main() {
    println!("cargo:rerun-if-changed=../dist");
    // Keep Tauri's manifest for the Common Controls v6 dependency.
    tauri_build::build();
}
