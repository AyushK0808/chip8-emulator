use std::env;
use std::path::PathBuf;

fn main() {
    // Vendored SDL2 MSVC libraries live in `desktop/lib`.
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let lib_dir = manifest_dir.join("lib");

    // Tell the linker where to find SDL2.lib / SDL2main.lib.
    println!("cargo:rustc-link-search=native={}", lib_dir.display());

    // Copy SDL2.dll next to the built executable so it can run.
    // OUT_DIR is target/<profile>/build/<pkg>-<hash>/out -> go up 3 to target/<profile>.
    if let Ok(out_dir) = env::var("OUT_DIR") {
        let profile_dir = PathBuf::from(&out_dir)
            .ancestors()
            .nth(3)
            .map(PathBuf::from);
        if let Some(profile_dir) = profile_dir {
            let src = lib_dir.join("SDL2.dll");
            let dst = profile_dir.join("SDL2.dll");
            if src.exists() {
                let _ = std::fs::copy(&src, &dst);
            }
        }
    }

    println!("cargo:rerun-if-changed=lib/SDL2.dll");
    println!("cargo:rerun-if-changed=build.rs");
}
