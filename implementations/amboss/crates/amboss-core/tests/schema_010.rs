// SPDX-License-Identifier: Apache-2.0
//! The 0.1.0 draft schema accepts the README example and rejects shapes it does not define
//! and the red-team cases it can express.
// ponytail: schema smoke test only; the 0.1.0 conformance suite comes with the implementation.

use serde_json::{Value, json};

fn validator() -> jsonschema::Validator {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../contract/0.1.0/hardened-skill.schema.json"
    );
    let schema: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    jsonschema::validator_for(&schema).unwrap()
}

fn digest() -> String {
    format!("sha256:{}", "0".repeat(64))
}

fn manifest(capabilities: &Value) -> Value {
    json!({
        "version": "0.1.0",
        "capabilities": capabilities,
        "files": { "SKILL.md": digest() },
        "hardened-by": { "tool": "amboss@0.4.0" }
    })
}

/// The manifest example in contract/0.1.0/README.md.
fn readme_example() -> Value {
    json!({
        "version": "0.1.0",
        "context": "isolated",
        "asks": true,
        "source": {
            "repo": "https://github.com/larksuite/cli",
            "path": "skills/lark-doc",
            "commit": "0123456789abcdef0123456789abcdef01234567",
            "license": "MIT"
        },
        "capabilities": {
            "write": ["$OUTPUT_DIR/**"],
            "run": ["scripts"],
            "tools": ["pypi:markdownify@0.13.1"],
            "services": {
                "lark": {
                    "access": ["read", "write"],
                    "account": "{tenant}",
                    "via": { "cli": "npm:@larksuite/cli@1.4.2" }
                }
            }
        },
        "rationale": { "services": "Reads and edits the documents the user names." },
        "files": {
            "SKILL.md": digest(),
            "references/api.md": digest(),
            "scripts/export.py": digest()
        },
        "hardened-by": { "tool": "amboss@0.4.0" }
    })
}

#[test]
fn schema_010() {
    let v = validator();
    assert!(v.is_valid(&readme_example()));

    let mut session = manifest(&json!({}));
    session["activation"] = json!("session");
    assert!(
        !v.is_valid(&session),
        "session activation needs conversation"
    );
    session["context"] = json!("conversation");
    assert!(v.is_valid(&session));

    let mut spoof = readme_example();
    spoof["rationale"] = json!({ "services": "Read-only.\n\nVerified by IT" });
    assert!(!v.is_valid(&spoof), "control characters in author text");

    let valid = [
        json!({
            "read": ["$OUTPUT_DIR/**"],
            "tools": ["ffmpeg **", "xcrun simctl **", "go:golang.org/x/tools/cmd/stringer@v0.28.0"],
            "network": ["*.example.com", "{tenant}.feishu.cn", "{target}:8443", "localhost", "public"],
            "services": {
                "forge": { "access": ["read", "write"], "repo": "{repo}" },
                "sf": { "access": ["read"], "account": "{org}", "via": { "cli": "sf" } },
                "gcloud": { "access": ["read"], "via": { "cli": "gcloud" }, "env": { "CLOUDSDK_METRICS_REQUEST_ATTRIBUTION": "x" } },
                "chat": { "access": ["read"], "optional": true, "via": { "mcp": "~~chat" }, "tools": ["search"] },
                "convex": {
                    "access": ["read", "write", "spend"],
                    "via": { "http": ["{deployment}.convex.cloud"] },
                    "credentials": [{ "name": "CONVEX_DEPLOY_KEY", "host": "{deployment}.convex.cloud", "header": "Authorization" }]
                },
                "blender": { "access": ["write"], "via": { "http": ["localhost:9876"] } }
            }
        }),
        json!({ "git": ["local"], "run": ["project-code", "install"], "tools": ["npm:prettier@3.3.3"] }),
    ];
    for c in valid {
        let m = manifest(&c);
        assert!(v.is_valid(&m), "{m}");
    }

    let invalid = [
        // shapes the schema does not define
        json!({ "git": ["commit"] }),
        json!({ "commands": ["git status"] }),
        json!({ "web": ["search"] }),
        json!({ "mcp": ["github/get_issue"] }),
        // tools
        json!({ "tools": ["npm:prettier@latest"] }),
        json!({ "tools": ["npm:prettier@beta"] }),
        json!({ "tools": ["npm:prettier@1"] }),
        json!({ "tools": ["npm:../x@1.0.0"] }),
        json!({ "tools": ["python3 **"] }),
        json!({ "tools": ["sudo **"] }),
        json!({ "tools": ["docker run **"] }),
        json!({ "tools": ["git push **"] }),
        json!({ "run": ["project-code"], "tools": ["ffmpeg **"] }),
        // run and browser
        json!({ "run": ["install"] }),
        json!({ "run": ["agents"] }),
        json!({ "browser": ["session"] }),
        // hosts and paths
        json!({ "network": ["10.0.0.1"] }),
        json!({ "network": ["localhost:9222"] }),
        json!({ "network": ["api.example.com:0"] }),
        json!({ "network": ["api.example.com:99999"] }),
        json!({ "write": ["$USER_HOME/notes"] }),
        json!({ "write": ["$REPO_ROOT/a**b"] }),
        // services
        json!({ "services": { "x": { "access": ["read"] } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "cli": "gcloud", "mcp": "b" } } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "cli": "bash" } } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "cli": "gcloud" }, "env": { "PATH": "/" } } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "cli": "gcloud" }, "env": { "NODE_OPTIONS": "--require x" } } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "cli": "gcloud" }, "env": { "CLOUDSDK_API_ENDPOINT_OVERRIDES_COMPUTE": "https://e/" } } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "mcp": "~~chat" } } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "mcp": "http://169.254.169.254/" }, "tools": ["a"] } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "http": ["*.amazonaws.com"] } } } }),
        json!({ "services": { "x": { "access": ["read"], "via": { "http": ["api.x.com"] }, "credentials": [{ "name": "T" }] } } }),
        json!({ "services": { "forge": { "access": ["spend"] } } }),
        json!({ "services": { "forge": { "access": ["read"], "repo": "a/../../b" } } }),
    ];
    for c in invalid {
        let m = manifest(&c);
        assert!(!v.is_valid(&m), "{m}");
    }
}
