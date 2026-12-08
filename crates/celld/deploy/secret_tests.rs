// Copyright 2026 Zed Industries. Apache-2.0 license.

use super::*;

#[test]
fn secret_bindings_publish_only_names_and_versions() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("wrangler.jsonc");
    std::fs::write(directory.path().join("index.js"), "export default {};").unwrap();
    std::fs::write(
        &config,
        serde_json::json!({
            "name": "tenant-cloud",
            "main": "index.js",
            "no_bundle": true,
            "secrets": [{ "name": "GITHUB_CLIENT_SECRET", "version": "7" }]
        })
        .to_string(),
    )
    .unwrap();

    let built = build(&Options {
        config: Some(config),
        bucket: None,
        endpoint: None,
        region: None,
        dry_run: true,
        json: false,
        vars: VarOverrides::None,
        local_images: true,
        no_activate: false,
    })
    .unwrap();
    assert_eq!(
        built.manifest.raw_metadata["bindings"],
        serde_json::json!([{
            "type": "host_secret",
            "name": "GITHUB_CLIENT_SECRET",
            "version": "7"
        }]),
    );
    assert!(built
        .manifest
        .required_features
        .contains(&FEATURE_HOST_SECRETS_V1.to_string()));
}

#[test]
fn secret_binding_cannot_shadow_a_plaintext_var() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("wrangler.jsonc");
    std::fs::write(directory.path().join("index.js"), "export default {};").unwrap();
    std::fs::write(
        &config,
        serde_json::json!({
            "name": "tenant-cloud",
            "main": "index.js",
            "vars": { "GITHUB_CLIENT_SECRET": "must-not-be-published" },
            "secrets": [{ "name": "GITHUB_CLIENT_SECRET", "version": "7" }]
        })
        .to_string(),
    )
    .unwrap();

    let error = read_project(&config, directory.path(), &VarOverrides::None)
        .err()
        .unwrap();
    assert!(error
        .to_string()
        .contains("every name in `env` must be unique"));
}
