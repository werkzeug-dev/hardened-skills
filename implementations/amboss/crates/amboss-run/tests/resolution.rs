// SPDX-License-Identifier: Apache-2.0
use amboss_run::workspace::{Grants, Roots};
use serde_json::{Value, json};
use std::fs;

#[test]
fn resolve_grants_in_disposable_filesystem() {
    let suite: Value = serde_json::from_str(include_str!(
        "../../../../../contract/0.6.0/conformance/paths.json"
    ))
    .unwrap();
    for case in suite["resolution"].as_array().unwrap() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let path = |value: &str| {
            assert!(!value.contains(".."));
            root.join(value.trim_start_matches('/'))
        };
        let roots = Roots {
            home: path(case["home"].as_str().unwrap()),
            work_dir: path(case["work_dir"].as_str().unwrap()),
            repo_root: case["repo_root"].as_str().map(path),
            temp: root.join("temp"),
            skill_state: root.join("state"),
            output: "output/self".into(),
        };
        fs::create_dir_all(&roots.home).unwrap();
        fs::create_dir_all(&roots.work_dir).unwrap();
        for (src, dst) in case["symlinks"].as_object().into_iter().flatten() {
            let dst = path(dst.as_str().unwrap());
            fs::create_dir_all(&dst).unwrap();
            std::os::unix::fs::symlink(dst, path(src)).unwrap();
        }
        let got = Grants::resolve(&json!({"read":[case["grant"]]}), &roots);
        assert_eq!(got.is_ok(), case["verdict"] == "allow", "{case}: {got:?}");
    }
}
