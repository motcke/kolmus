//! Puts every file of core/lang into the program, as FILES: a language is added by adding its file. Hebrew is first and
//! English second, as src/ui.rs counts on, and the others follow by their codes.
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=lang");
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("lang");
    let mut codes: Vec<String> = fs::read_dir(&dir).unwrap().filter_map(|f| f.unwrap().file_name().to_str()?.strip_suffix(".properties").map(String::from)).collect();
    codes.sort_by_key(|c| (c != "he", c != "en", c.clone()));
    let files: String = codes.iter().map(|c| format!("({c:?}, include_str!({:?})),\n", dir.join(format!("{c}.properties")))).collect();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("files.rs"), format!("const FILES: &[(&str, &str)] = &[\n{files}];\n")).unwrap();
}
