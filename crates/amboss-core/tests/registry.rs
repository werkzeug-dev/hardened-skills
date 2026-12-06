// SPDX-License-Identifier: AGPL-3.0-or-later
//! Every registry entry (`registry/<skill>/<version>/`) conforms to the contract.

use std::fs;
use std::path::{Path, PathBuf};

use amboss_core::{policy, skill};

fn registry() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registry")
}

fn entries() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = fs::read_dir(registry())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .flat_map(|skill| fs::read_dir(skill).unwrap().map(|v| v.unwrap().path()))
        .collect();
    out.sort();
    out
}

#[test]
fn registry_entries_conform() {
    let entries = entries();
    assert!(!entries.is_empty(), "registry is empty");
    for dir in entries {
        let errors = policy::check_dir(&dir).unwrap();
        assert!(errors.is_empty(), "{}: {errors:#?}", dir.display());

        let fm =
            skill::frontmatter(&fs::read_to_string(dir.join(skill::SKILL_MD)).unwrap()).unwrap();
        let skill_dir = dir.parent().unwrap().file_name().unwrap().to_str().unwrap();
        assert_eq!(
            fm["name"],
            skill_dir,
            "{}: name must match its directory",
            dir.display()
        );
    }
}

#[test]
fn tampering_is_detected() {
    let tmp = tempfile::tempdir().unwrap();
    let src = registry().join("tdd/1.3.1");
    for rel in skill::bundled_files(&src)
        .unwrap()
        .into_iter()
        .chain([skill::HARDENED_YAML.to_string()])
    {
        let dst = tmp.path().join(&rel);
        fs::create_dir_all(dst.parent().unwrap()).unwrap();
        fs::copy(src.join(&rel), dst).unwrap();
    }
    assert!(policy::check_dir(tmp.path()).unwrap().is_empty());

    fs::write(tmp.path().join("tests.md"), "tampered").unwrap();
    fs::write(tmp.path().join("extra.md"), "smuggled").unwrap();
    assert_eq!(
        policy::check_dir(tmp.path()).unwrap(),
        [
            "files: extra.md is bundled but not pinned".to_string(),
            format!(
                "files: tests.md does not match its digest (changed on purpose? amboss pin {})",
                tmp.path().display()
            )
        ]
    );
}
