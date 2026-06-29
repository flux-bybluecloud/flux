use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct FluxManifest {
    pub package: PackageInfo,
    pub dependencies: Option<HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
    pub authors: Option<Vec<String>>,
}

impl FluxManifest {
    pub fn parse_from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let content = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read manifest file: {}", e))?;
        
        toml::from_str(&content)
            .map_err(|e| format!("Failed to parse Flux.toml: {}", e))
    }
}
