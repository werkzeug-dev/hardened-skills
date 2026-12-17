// SPDX-License-Identifier: Apache-2.0
use std::process::Command;

#[test]
fn report_keeps_valid_rows_and_enforces_policy() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_amboss"))
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../.."))
            .args(["inspect", "--json"])
            .args(args)
            .output()
            .unwrap()
    };
    let research = "registry/research/1.3.1";
    assert!(run(&[research]).status.success());
    assert!(!run(&[research, "--deny-disclosure"]).status.success());
    let out = run(&[research, "missing-skill"]);
    assert!(!out.status.success());
    let rows: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(rows[0]["integrity"], "verified");
    assert_eq!(rows[0]["publisher"], "unverified");
    assert_eq!(rows[0]["enforcement"], "none");
    assert_eq!(
        rows[0]["disclosure_routes"],
        serde_json::json!(["network", "provider"])
    );
    assert_eq!(rows[1]["integrity"], "failed");
}
