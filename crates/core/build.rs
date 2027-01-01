//! Works out a mark of everything that can change how a world turns out: the
//! engine's source, the scorecard that measures it, and how they are compiled.
//! `examples/scorecard.rs` knows by it which finished worlds it may use again.
//! The documents built into the program are no part of it, as no world reads them.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

fn main() {
    let mut files = vec![PathBuf::from("examples/scorecard.rs"), PathBuf::from("../../Cargo.toml"), PathBuf::from("../../Cargo.lock")];
    files.extend(std::fs::read_dir("src").expect("src").map(|x| x.expect("a file").path()));
    files.sort();
    let mut mark = DefaultHasher::new();
    for file in &files {
        (file, std::fs::read(file).ok()).hash(&mut mark);
    }
    println!("cargo:rerun-if-changed=src");
    for file in &files {
        println!("cargo:rerun-if-changed={}", file.display());
    }
    for name in ["TARGET", "PROFILE", "OPT_LEVEL"] {
        println!("cargo:rerun-if-env-changed={name}");
        std::env::var(name).ok().hash(&mut mark);
    }
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    // Where the notes of a watched run lie (tools/build-fast.sh) says nothing of
    // the world: they move code about and change no sum.
    let flags = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    flags.split('\u{1f}').filter(|f| !f.starts_with("profile-use=")).for_each(|f| f.hash(&mut mark));
    let compiler = std::env::var("RUSTC").ok().and_then(|rustc| std::process::Command::new(rustc).arg("-vV").output().ok());
    compiler.map(|x| x.stdout).hash(&mut mark);
    println!("cargo:rustc-env=ENGINE_MARK={:016x}", mark.finish());
}
