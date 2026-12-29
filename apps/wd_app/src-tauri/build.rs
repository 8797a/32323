fn main() {
    println!("cargo:rerun-if-env-changed=WD_RELAY_URL");
    tauri_build::build()
}
