use std::collections::HashMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const STALE_AGE: Duration = Duration::from_secs(600);

const WORKSPACE_PREFIXES: &[&str] = &["frontend", "libfrontend", "shared", "libshared"];

fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=styles");

    let Some(target_dir) = find_target_dir() else {
        return;
    };

    let _ = fs::remove_dir_all(target_dir.join("debug").join("incremental"));
    prune_workspace_deps(&target_dir.join("debug").join("deps"), WORKSPACE_PREFIXES);

    let wasm_root = target_dir.join("wasm32-unknown-unknown");
    if wasm_root.is_dir() {
        if let Ok(entries) = fs::read_dir(&wasm_root) {
            for entry in entries.flatten() {
                let profile_dir = entry.path();
                if profile_dir.is_dir() {
                    let _ = fs::remove_dir_all(profile_dir.join("incremental"));
                    prune_workspace_deps(&profile_dir.join("deps"), WORKSPACE_PREFIXES);
                }
            }
        }
    }

    if env::var("PROFILE").as_deref() == Ok("release") {
        let _ = fs::remove_dir_all(wasm_root.join("debug"));
        let _ = fs::remove_dir_all(target_dir.join("wasm-bindgen").join("debug"));
    }
}

fn find_target_dir() -> Option<PathBuf> {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR")?);
    out_dir
        .ancestors()
        .find(|p| p.file_name() == Some(OsStr::new("target")))
        .map(Path::to_path_buf)
}

fn prune_workspace_deps(deps_dir: &Path, prefixes: &[&str]) {
    let Ok(entries) = fs::read_dir(deps_dir) else {
        return;
    };

    let mut groups: HashMap<(String, String), Vec<(SystemTime, PathBuf)>> = HashMap::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some((prefix, ext)) = parse_hashed_artifact(name) else {
            continue;
        };
        if !prefixes.contains(&prefix) {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        groups
            .entry((prefix.to_string(), ext.to_string()))
            .or_default()
            .push((modified, path));
    }

    for mut files in groups.into_values() {
        if files.len() <= 1 {
            continue;
        }
        let now = SystemTime::now();
        files.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        // Keep the newest file and any freshly built variants from the active compilation.
        for (modified, old_path) in &files[..files.len() - 1] {
            if now
                .duration_since(*modified)
                .ok()
                .is_some_and(|age| age > STALE_AGE)
            {
                let _ = fs::remove_file(old_path);
            }
        }
    }
}

fn parse_hashed_artifact(name: &str) -> Option<(&str, &str)> {
    let (stem, ext) = match name.split_once('.') {
        Some((s, e)) => (s, e),
        None => (name, ""),
    };
    let (prefix, hash) = stem.rsplit_once('-')?;
    if hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f')) {
        Some((prefix, ext))
    } else {
        None
    }
}
