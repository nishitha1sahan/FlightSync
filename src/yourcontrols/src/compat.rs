//! Aircraft support information, read from the definition files that are actually installed.

use serde::Serialize;
use serde_yaml::Value;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::Path,
};

#[derive(Debug, Serialize, Default, Clone)]
pub struct Profile {
    pub file: String,
    /// Aircraft version named in the original project's supported list, if it is on it
    pub listed_version: Option<String>,
    pub modules: Vec<String>,
    pub missing: Vec<String>,
}

#[derive(Debug, Serialize, Default, Clone)]
pub struct Aircraft {
    pub name: String,
    pub fs2020: Option<Profile>,
    pub fs2024: Option<Profile>,
}

fn supported_versions(path: &Path) -> HashMap<String, String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .map(|line| {
            let mut parts = line.splitn(2, '#');
            let name = parts.next().unwrap_or_default().trim().to_string();
            let version = parts.next().unwrap_or_default().trim().to_string();
            (name, version)
        })
        .collect()
}

fn collect_includes(
    root: &Path,
    file: &str,
    seen: &mut BTreeSet<String>,
    missing: &mut BTreeSet<String>,
) {
    let yaml: Option<Value> = fs::read_to_string(root.join(file))
        .ok()
        .and_then(|text| serde_yaml::from_str(text.trim_start_matches('\u{feff}')).ok());

    let yaml = match yaml {
        Some(yaml) => yaml,
        None => {
            missing.insert(file.to_string());
            return;
        }
    };

    for include in yaml["include"].as_sequence().into_iter().flatten() {
        if let Some(include) = include.as_str() {
            if seen.insert(include.to_string()) {
                collect_includes(root, include, seen, missing);
            }
        }
    }
}

fn file_stem(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .map(|x| x.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// `root` is the directory that holds `definitions/`
pub fn scan(root: &Path) -> Vec<Aircraft> {
    let mut all: BTreeMap<String, Aircraft> = BTreeMap::new();

    for (sim, list) in [
        ("FS2020", "Supported_2020.md"),
        ("FS2024", "Supported_2024.md"),
    ] {
        let listed = supported_versions(&root.join("definitions").join(list));
        let directory = format!("definitions/{}/aircraft", sim);
        let entries = match fs::read_dir(root.join(&directory)) {
            Ok(entries) => entries,
            Err(_) => continue,
        };

        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().to_string();
            let name = match file.strip_suffix(".yaml") {
                Some(name) => name.to_string(),
                None => continue,
            };

            let mut seen = BTreeSet::new();
            let mut missing = BTreeSet::new();
            collect_includes(
                root,
                &format!("{}/{}", directory, file),
                &mut seen,
                &mut missing,
            );

            let profile = Profile {
                file,
                listed_version: listed.get(&name).cloned(),
                modules: seen
                    .iter()
                    .filter(|x| !missing.contains(*x))
                    .map(|x| file_stem(x))
                    .collect(),
                missing: missing.iter().map(|x| file_stem(x)).collect(),
            };

            let aircraft = all.entry(name.clone()).or_insert_with(|| Aircraft {
                name,
                ..Default::default()
            });

            if sim == "FS2020" {
                aircraft.fs2020 = Some(profile);
            } else {
                aircraft.fs2024 = Some(profile);
            }
        }
    }

    all.into_iter().map(|(_, aircraft)| aircraft).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repository_root() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
    }

    #[test]
    fn lists_shipped_profiles_without_missing_includes() {
        let aircraft = scan(repository_root());

        assert_eq!(aircraft.iter().filter(|x| x.fs2020.is_some()).count(), 148);
        assert_eq!(aircraft.iter().filter(|x| x.fs2024.is_some()).count(), 11);

        for profile in aircraft
            .iter()
            .flat_map(|x| x.fs2020.iter().chain(&x.fs2024))
        {
            assert_eq!(profile.missing, Vec::<String>::new(), "{}", profile.file);
        }
    }

    #[test]
    fn reports_listed_versions_and_missing_modules() {
        let root = std::env::temp_dir().join(format!("fs-compat-{}", std::process::id()));
        let aircraft_dir = root.join("definitions/FS2020/aircraft");
        fs::create_dir_all(&aircraft_dir).unwrap();
        fs::write(
            aircraft_dir.join("Test.yaml"),
            "include:\n  - definitions/FS2020/modules/nope.yaml\n",
        )
        .unwrap();
        fs::write(
            root.join("definitions/Supported_2020.md"),
            "- Test # v1.2\n",
        )
        .unwrap();

        let aircraft = scan(&root);
        fs::remove_dir_all(&root).ok();

        let profile = aircraft[0].fs2020.as_ref().unwrap();
        assert_eq!(profile.listed_version.as_deref(), Some("v1.2"));
        assert_eq!(profile.missing, vec!["nope".to_string()]);
        assert!(aircraft[0].fs2024.is_none());
    }
}
