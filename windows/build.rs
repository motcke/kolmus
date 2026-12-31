//! The icon, and the manifest: sharp letters on every screen, and the controls of today's Windows.
fn main() {
    println!("cargo:rerun-if-changed=res");
    #[cfg(windows)]
    embed_resource::compile("res/kolmus.rc", embed_resource::NONE).manifest_required().unwrap();
}
