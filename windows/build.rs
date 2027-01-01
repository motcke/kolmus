//! The icon, the number of the version, and the manifest: sharp letters on every screen, and the controls of today's Windows.
fn main() {
    println!("cargo:rerun-if-changed=res");
    #[cfg(windows)]
    {
        let version = format!("KOLMUS_VERSION={},0", std::env::var("CARGO_PKG_VERSION").unwrap().replace('.', ","));
        embed_resource::compile("res/kolmus.rc", [version]).manifest_required().unwrap();
    }
}
