//! 把 flags/*.png 编进程序，界面离线也能显示国旗。
use std::{env, fs, path::PathBuf};

fn main() {
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("flags");
    println!("cargo:rerun-if-changed=flags");
    let mut arms = String::new();
    for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "png") {
            let code = path.file_stem().unwrap().to_string_lossy().to_ascii_uppercase();
            arms.push_str(&format!(
                "        {code:?} => Some(include_bytes!({:?}).as_slice()),\n",
                path.display().to_string()
            ));
        }
    }
    let source = format!(
        "pub fn flag(code: &str) -> Option<&'static [u8]> {{\n    match code {{\n{arms}        _ => None,\n    }}\n}}\n"
    );
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("flags.rs"), source).unwrap();
}
