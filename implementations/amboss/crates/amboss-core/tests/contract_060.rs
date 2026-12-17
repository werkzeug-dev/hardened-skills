// SPDX-License-Identifier: Apache-2.0
//! amboss-core against the manifest layer of the 0.6.0 conformance suite.

use std::fs;
use std::path::{Path, PathBuf};

use amboss_core::{command, consent, glob, policy, skill};
use serde_json::{Value, json};

fn contract() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../contract/0.6.0")
}

fn load(rel: &str) -> Value {
    let path = contract().join(rel);
    serde_json::from_str(&fs::read_to_string(&path).unwrap())
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn section(rel: &str, key: &str) -> Vec<Value> {
    load(rel)[key].as_array().unwrap().clone()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn every_suite_file_parses() {
    let mut dirs = vec![contract().join("conformance")];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "json") {
                let rel = path.strip_prefix(contract()).unwrap();
                load(rel.to_str().unwrap());
            }
        }
    }
}

/// Every rule, including strict YAML, forbidden targets, the command list and vendor profiles.
/// The skill is named `self`.
#[test]
fn manifests() {
    for case in section("conformance/manifests.json", "cases") {
        let id = &case["id"];
        let valid = case["valid"].as_bool().unwrap();
        let errors = match skill::parse_manifest(case["manifest"].as_str().unwrap()) {
            Ok(m) => policy::check_manifest(&m, Some("self")),
            Err(e) => vec![format!("{e:#}")],
        };
        assert_eq!(errors.is_empty(), valid, "{id}: {errors:?}");
    }
}

#[test]
fn values() {
    for case in section("conformance/values.json", "cases") {
        if case["needs"] == "public-suffix-list" {
            // ponytail: amboss does not bundle the Public Suffix List; amboss-run refuses every
            // `*.` host at run time instead. Check these when it does.
            continue;
        }
        let value = case["value"].clone();
        let mut manifest = json!({
            "version": "0.6.0",
            "capabilities": {},
            "files": { "SKILL.md": format!("sha256:{}", "0".repeat(64)) },
            "hardened-by": { "tool": "test" },
        });
        match case["kind"].as_str().unwrap() {
            "skill" => manifest["skills"] = json!([value]),
            kind => manifest["capabilities"][kind] = json!([value]),
        }
        let errors = policy::check_manifest(&manifest, Some("self"));
        assert_eq!(
            errors.is_empty(),
            case["valid"].as_bool().unwrap(),
            "{case}: {errors:?}"
        );
    }
}

#[test]
fn globs() {
    for case in section("conformance/paths.json", "glob") {
        let (pattern, path) = (
            case["pattern"].as_str().unwrap(),
            case["path"].as_str().unwrap(),
        );
        let matches = if case["filesystem"] == "case-insensitive" {
            glob::matches_nocase(pattern, path)
        } else {
            glob::matches(pattern, path)
        };
        assert_eq!(matches, case["matches"].as_bool().unwrap(), "{case}");
    }
}

#[test]
fn forbidden_targets() {
    for case in section("conformance/paths.json", "forbidden") {
        let path = case["path"].as_str().unwrap();
        let got = match policy::target_path(path) {
            Some(policy::Target::Hidden) => json!("hidden"),
            Some(policy::Target::ReadOnly) => json!("read-only"),
            None => Value::Null,
        };
        assert_eq!(got, case["target"], "{case}");
    }
}

#[test]
fn command_patterns() {
    let resolve = |name: &str| Some(PathBuf::from(format!("/usr/bin/{name}")));
    for case in section("conformance/commands.json", "match") {
        let argv = strings(&case["argv"]);
        assert_eq!(
            command::matches(case["pattern"].as_str().unwrap(), &argv, &resolve),
            case["matches"].as_bool().unwrap(),
            "{case}"
        );
    }
}

#[test]
fn wrappers() {
    for case in section("conformance/commands.json", "unwrap") {
        let got = command::unwrap(&strings(&case["argv"]));
        match &case["runs"] {
            Value::Null => assert!(got.is_err(), "{case}: {got:?}"),
            runs => assert_eq!(got.unwrap(), [strings(runs)], "{case}"),
        }
    }
}

#[test]
fn risk_classes() {
    for case in section("conformance/risk-classes.json", "cases") {
        assert_eq!(
            policy::risk_class(&case),
            case["class"].as_str().unwrap(),
            "{case}"
        );
    }
}

#[test]
fn consent_changes() {
    for case in section("conformance/consent.json", "cases") {
        // Both sides are skills that verify.
        for side in ["before", "after"] {
            let r = &case[side];
            let manifest = json!({
                "version": "0.6.0",
                "context": r["context"],
                "activation": r["activation"],
                "asks": r["asks"],
                "capabilities": r["capabilities"],
                "files": { "SKILL.md": format!("sha256:{}", "0".repeat(64)) },
                "hardened-by": { "tool": "test" },
            });
            let errors = policy::check_manifest(&manifest, Some("self"));
            assert!(errors.is_empty(), "{} {side}: {errors:?}", case["id"]);
        }
        let mut after = case["after"].clone();
        if case["repo_root_changed"] == true {
            after["roots"] = json!("elsewhere");
        }
        let got = match consent::change(&case["before"], &after) {
            consent::Change::None => "none",
            consent::Change::Notify(_) => "notify",
            consent::Change::Ask(_) => "ask",
        };
        assert_eq!(got, case["expect"].as_str().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn directories() {
    for case in section("conformance/directories.json", "cases") {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        fs::write(dir.join("SKILL.md"), case["skill"].as_str().unwrap()).unwrap();
        if let Some(extra) = case["extra"].as_str() {
            fs::write(dir.join("extra.txt"), extra).unwrap();
        }
        let result = policy::check_dir(dir);
        assert_eq!(
            result.as_ref().is_ok_and(Vec::is_empty),
            case["valid"].as_bool().unwrap(),
            "{}: {result:?}",
            case["id"]
        );
        if case["valid"] == true {
            assert_eq!(
                skill::manifest_digest(dir).unwrap(),
                case["manifest_digest"]
            );
        }
    }
}
