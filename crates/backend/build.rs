use std::collections::HashMap;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const STALE_AGE: Duration = Duration::from_secs(600);

const WORKSPACE_PREFIXES: &[&str] = &[
    "backend",
    "libbackend",
    "shared",
    "libshared",
    "api_integration",
];

fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=tests");

    let Some(target_dir) = find_target_dir() else {
        return;
    };

    for profile in ["debug", "release"] {
        let profile_dir = target_dir.join(profile);
        if !profile_dir.is_dir() {
            continue;
        }

        let _ = fs::remove_dir_all(profile_dir.join("incremental"));
        let deps_dir = profile_dir.join("deps");

        if profile == "debug" {
            remove_pdb_files(&profile_dir);
            remove_pdb_files(&deps_dir);
        }

        prune_workspace_deps(&deps_dir, WORKSPACE_PREFIXES);
    }
}

fn find_target_dir() -> Option<PathBuf> {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR")?);
    out_dir
        .ancestors()
        .find(|p| p.file_name() == Some(OsStr::new("target")))
        .map(Path::to_path_buf)
}

fn remove_pdb_files(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension() == Some(OsStr::new("pdb")) && path.is_file() {
            let _ = fs::remove_file(path);
        }
    }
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
