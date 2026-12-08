// Copyright 2026 Zed Industries. Apache-2.0 license.

use super::*;

#[test]
fn resolves_only_a_declared_secret_for_its_worker_and_version() {
    let directory = tempfile::tempdir().unwrap();
    let secret = directory.path().join("github-client-secret");
    std::fs::write(&secret, "oauth-secret").unwrap();
    let config = directory.path().join("bindings.json");
    std::fs::write(
        &config,
        serde_json::json!({
            "tenant-cloud": {
                "GITHUB_CLIENT_SECRET": {
                    "path": secret,
                    "version": "7"
                }
            }
        })
        .to_string(),
    )
    .unwrap();

    assert_eq!(
        resolve_from_file(
            &config,
            "tenant-cloud",
            &[SecretBinding {
                name: "GITHUB_CLIENT_SECRET".into(),
                version: "7".into(),
            }],
        )
        .unwrap(),
        [("GITHUB_CLIENT_SECRET".into(), "oauth-secret".into())]
    );
}

#[test]
fn refuses_an_unapproved_secret_without_exposing_other_files() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("secret"), "sensitive oauth value").unwrap();
    let config = directory.path().join("bindings.json");
    std::fs::write(
        &config,
        serde_json::json!({
            "tenant-cloud": {
                "GITHUB_CLIENT_SECRET": {
                    "path": directory.path().join("secret"),
                    "version": "7"
                }
            }
        })
        .to_string(),
    )
    .unwrap();

    let error = resolve_from_file(
        &config,
        "delta-server",
        &[SecretBinding {
            name: "GITHUB_CLIENT_SECRET".into(),
            version: "7".into(),
        }],
    )
    .unwrap_err();
    assert!(error.to_string().contains("not allowed by this node"));
    assert!(!error.to_string().contains("sensitive oauth value"));
}

#[test]
fn refuses_a_secret_version_the_node_does_not_provide() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("bindings.json");
    std::fs::write(
        &config,
        serde_json::json!({
            "tenant-cloud": {
                "GITHUB_CLIENT_SECRET": {
                    "path": directory.path().join("secret"),
                    "version": "7"
                }
            }
        })
        .to_string(),
    )
    .unwrap();

    let error = resolve_from_file(
        &config,
        "tenant-cloud",
        &[SecretBinding {
            name: "GITHUB_CLIENT_SECRET".into(),
            version: "8".into(),
        }],
    )
    .unwrap_err();
    assert!(error.to_string().contains("requests version \"8\""));
}

#[test]
fn refuses_a_missing_mounted_file() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("bindings.json");
    std::fs::write(
        &config,
        serde_json::json!({
            "tenant-cloud": {
                "GITHUB_CLIENT_SECRET": {
                    "path": directory.path().join("not-mounted"),
                    "version": "7"
                }
            }
        })
        .to_string(),
    )
    .unwrap();

    let error = resolve_from_file(
        &config,
        "tenant-cloud",
        &[SecretBinding {
            name: "GITHUB_CLIENT_SECRET".into(),
            version: "7".into(),
        }],
    )
    .unwrap_err();
    assert!(error.to_string().contains("read secret binding"));
}

#[test]
fn refuses_a_secret_that_shadows_another_binding_in_a_published_manifest() {
    let metadata = serde_json::json!({
        "bindings": [
            { "type": "plain_text", "name": "GITHUB_CLIENT_SECRET", "text": "wrong" },
            { "type": "host_secret", "name": "GITHUB_CLIENT_SECRET", "version": "7" }
        ]
    });
    assert!(requested(&metadata)
        .unwrap_err()
        .to_string()
        .contains("collides with another binding"));
}
