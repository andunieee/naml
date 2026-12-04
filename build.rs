use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=NAML_VERSION");

    for path in [".git/HEAD", ".git/refs/tags"] {
        if Path::new(path).exists() {
            println!("cargo:rerun-if-changed={path}");
        }
    }

    let version = std::env::var("NAML_VERSION")
        .ok()
        .filter(|version| !version.trim().is_empty())
        .or_else(git_version)
        .unwrap_or_else(|| "dev".to_owned());

    println!("cargo:rustc-env=NAML_VERSION={version}");
}

/// the version comes from the git tag, so releases only have to tag a commit
fn git_version() -> Option<String> {
    let output = Command::new("git")
        .args([
            "describe",
            "--tags",
            "--always",
            "--dirty",
            "--match",
            "v*",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }

    let description = String::from_utf8(output.stdout).ok()?;
    let description = description.trim();
    if description.is_empty() {
        return None;
    }
    Some(
        description
            .strip_prefix('v')
            .unwrap_or(description)
            .to_owned(),
    )
}
