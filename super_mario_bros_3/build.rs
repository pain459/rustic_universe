//! Build script: embed a build identifier so the running binary can be
//! identified unambiguously.

use std::process::Command;

fn main() {
    // Re-run if any source file changes.
    println!("cargo:rerun-if-changed=src/main.rs");
    println!("cargo:rerun-if-changed=src/game.rs");
    println!("cargo:rerun-if-changed=src/player.rs");
    println!("cargo:rerun-if-changed=src/levels.rs");

    // Try to get the current git commit.
    let commit = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    // Use the build timestamp as a fallback discriminator.
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string());

    println!("cargo:rustc-env=SMB3_BUILD_ID={} ({})", commit, timestamp);
}