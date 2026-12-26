use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=../dist");
    embed_airfoil_library();
    tauri_build::build();
}

/// Writes `airfoil_library.rs` with an array of all airfoil files in `data/airfoils`.
fn embed_airfoil_library() {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../data/airfoils");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = airfoil_files(&root.canonicalize().expect("data/airfoils exists"));
    files.sort();

    let mut code = String::from("[\n");
    for file in files {
        writeln!(code, "    include_str!({:?}),", file.display().to_string()).unwrap();
    }
    code.push_str("]\n");
    let target = Path::new(&env::var("OUT_DIR").unwrap()).join("airfoil_library.rs");
    fs::write(target, code).unwrap();
}

fn airfoil_files(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).expect("airfoil folder is readable");
    entries
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                airfoil_files(&path)
            } else if path.extension().is_some_and(|e| e == "liftoff") {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}
