// Copyright 2026 Zed Industries. Apache-2.0 license.

//! Resolves Worker secret bindings from operator-controlled files at deployment load.

// Deployment loading runs outside the Actor execution domain.
#![allow(clippy::disallowed_methods)]

use anyhow::{ensure, Context};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A deployment may request only a logical binding and a required version.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SecretBinding {
    pub name: String,
    pub version: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MountedSecret {
    path: PathBuf,
    version: String,
}

type HostSecrets = BTreeMap<String, BTreeMap<String, MountedSecret>>;

pub(crate) fn requested(metadata: &Value) -> anyhow::Result<Vec<SecretBinding>> {
    let Some(bindings) = metadata.get("bindings").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    let mut names = BTreeMap::<&str, usize>::new();
    for binding in bindings {
        if let Some(name) = binding.get("name").and_then(Value::as_str) {
            *names.entry(name).or_default() += 1;
        }
    }
    bindings
        .iter()
        .filter(|binding| binding.get("type").and_then(Value::as_str) == Some("host_secret"))
        .map(|binding| {
            let name = binding
                .get("name")
                .and_then(Value::as_str)
                .context("secret binding has no name")?;
            let version = binding
                .get("version")
                .and_then(Value::as_str)
                .context("secret binding has no version")?;
            ensure!(
                !version.trim().is_empty() && version.len() <= 256,
                "secret binding {name:?} has an invalid version"
            );
            ensure!(
                names.get(name) == Some(&1),
                "secret binding {name:?} collides with another binding"
            );
            Ok(SecretBinding {
                name: name.to_string(),
                version: version.to_string(),
            })
        })
        .collect()
}

pub(crate) fn resolve(
    script: &str,
    bindings: &[SecretBinding],
) -> anyhow::Result<Vec<(String, String)>> {
    if bindings.is_empty() {
        return Ok(Vec::new());
    }
    let path = std::env::var_os("CELLD_SECRET_BINDINGS_FILE")
        .context("CELLD_SECRET_BINDINGS_FILE is required for secret bindings")?;
    resolve_from_file(Path::new(&path), script, bindings)
}

fn resolve_from_file(
    config_path: &Path,
    script: &str,
    bindings: &[SecretBinding],
) -> anyhow::Result<Vec<(String, String)>> {
    let config = std::fs::read(config_path)
        .with_context(|| format!("read host secret bindings from {}", config_path.display()))?;
    let secrets: HostSecrets =
        serde_json::from_slice(&config).context("parse host secret bindings")?;
    let mut resolved = Vec::with_capacity(bindings.len());
    for binding in bindings {
        let mounted = secrets
            .get(script)
            .and_then(|script| script.get(&binding.name));
        let mounted = mounted.with_context(|| {
            format!(
                "secret binding {:?} of script {script:?} is not allowed by this node",
                binding.name
            )
        })?;
        ensure!(
            mounted.version == binding.version,
            "secret binding {:?} of script {script:?} requests version {:?}, but this node provides {:?}",
            binding.name,
            binding.version,
            mounted.version,
        );
        ensure!(
            mounted.path.is_absolute(),
            "secret binding {:?} of script {script:?} must use an absolute host path",
            binding.name
        );
        let value = std::fs::read_to_string(&mounted.path).with_context(|| {
            format!(
                "read secret binding {:?} of script {script:?}",
                binding.name
            )
        })?;
        resolved.push((binding.name.clone(), value));
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests;
