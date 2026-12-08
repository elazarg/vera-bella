//! Build identity for replays and batch output: the git commit plus a dirty marker
//! (`RB_BUILD_ID`, e.g. `4683fe5a1b2c-dirty`), or `unknown` when git or the repository is not
//! available (a source tarball, a build outside the checkout). `RB_BUILD_ID` in the environment
//! overrides it.
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() { return None }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    // An explicit id (tools/refbin.sh builds from a source copy without .git).
    println!("cargo:rerun-if-env-changed=RB_BUILD_ID");
    let id = if let Some(id) = std::env::var("RB_BUILD_ID").ok().filter(|s| !s.is_empty()) { id } else {
        match git(&["rev-parse", "--short=12", "HEAD"]) {
            Some(rev) if !rev.is_empty() => {
                // Untracked files count too (a new source file is part of the build).
                let dirty = git(&["status", "--porcelain"]).map(|s| !s.is_empty());
                match dirty { Some(true) => format!("{rev}-dirty"), Some(false) => rev, None => format!("{rev}-unknown-state") }
            }
            _ => "unknown".to_string(),
        }
    };
    println!("cargo:rustc-env=RB_BUILD_ID={id}");
    // Re-run when the commit or the index moves, or when any source changes (dirty state).
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if let Some(git_dir) = git(&["rev-parse", "--git-dir"]) {
        let g = std::path::Path::new(&git_dir);
        let g = if g.is_absolute() { g.to_path_buf() } else { std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(g) };
        for f in ["HEAD", "index", "refs"] { println!("cargo:rerun-if-changed={}", g.join(f).display()); }
    }
    for d in ["crates", "data", "Cargo.toml", "Cargo.lock", "render", "docs"] { println!("cargo:rerun-if-changed={}", root.join(d).display()); }
}
