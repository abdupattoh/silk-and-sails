//! The version is `major.minor` from Cargo.toml and the number of commits, so
//! it goes up with every commit without anyone editing it.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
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
