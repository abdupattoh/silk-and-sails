//! The version is `major.minor` from Cargo.toml and the number of commits, so
//! it goes up with every commit without anyone editing it.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The files that make England in 1700, as the trials list them, for the app to
/// hold: a Rust list of their texts.
fn england_in_1700() {
    let root = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let list = root.join("trials/britain/world_1700.txt");
    println!("cargo:rerun-if-changed={}", list.display());
    let files = std::fs::read_to_string(&list).expect("the list of files for 1700");
    let texts: String = files.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| format!("include_str!({:?}),\n", root.join(l))).collect();
    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("england_1700.rs");
    std::fs::write(out, format!("&[\n{texts}]")).unwrap();
}

fn main() {
    england_in_1700();
    // Written on every commit and checkout.
    if let Some(path) = git(&["rev-parse", "--git-path", "logs/HEAD"]) {
        println!("cargo:rerun-if-changed={path}");
    }
    let base = format!(
        "{}.{}",
        std::env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_default(),
        std::env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_default()
    );
    // A shallow clone cannot count its commits, so it must not pretend to.
    let shallow = git(&["rev-parse", "--is-shallow-repository"]).as_deref() != Some("false");
    let commits = git(&["rev-list", "--count", "HEAD"]).filter(|_| !shallow);
    let hash = git(&["rev-parse", "--short", "HEAD"]);
    let version = match (commits, hash) {
        (Some(n), Some(h)) => format!("v{base}.{n} ({h})"),
        (None, Some(h)) => format!("v{base}.? ({h})"),
        _ => format!("v{base} (not from git)"),
    };
    println!("cargo:rustc-env=APP_VERSION={version}");
}
