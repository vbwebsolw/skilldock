//! Bounded, non-executing Agent Skill manifest parsing and validation.

use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use thiserror::Error;

pub const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
const MAX_FRONTMATTER_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedManifest {
    pub name: String,
    pub description: String,
    pub license: Option<String>,
    pub compatibility: Option<String>,
    pub allowed_tools: Option<String>,
    pub source_path: PathBuf,
}

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("manifest I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("manifest exceeds the 65536-byte limit")]
    TooLarge,
    #[error("manifest must begin with YAML frontmatter delimiter (---)")]
    MissingFrontmatter,
    #[error("frontmatter is missing its closing delimiter")]
    UnterminatedFrontmatter,
    #[error("frontmatter exceeds the 16384-byte limit")]
    FrontmatterTooLarge,
    #[error("invalid YAML frontmatter: {0}")]
    InvalidYaml(String),
    #[error("invalid skill name: {0}")]
    InvalidName(String),
    #[error("invalid description: {0}")]
    InvalidDescription(String),
}

#[derive(Debug, Deserialize)]
struct RawManifest {
    name: Option<String>,
    description: Option<String>,
    license: Option<String>,
    compatibility: Option<String>,
    #[serde(rename = "allowed-tools")]
    allowed_tools: Option<String>,
    metadata: Option<BTreeMap<String, serde_yaml::Value>>,
}

/// Read and validate a SKILL.md file. The file is treated strictly as data.
pub fn validate_manifest(path: &Path) -> Result<ValidatedManifest, ManifestError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
        return Err(ManifestError::InvalidYaml(
            "manifest must be a regular, non-symlink file".into(),
        ));
    }
    if metadata.len() > MAX_MANIFEST_BYTES {
        return Err(ManifestError::TooLarge);
    }

    // Read at most limit + 1 bytes to remain bounded even if the file changes
    // between metadata inspection and reading.
    use std::io::Read;
    let mut file = fs::File::open(path)?;
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_MANIFEST_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(ManifestError::TooLarge);
    }
    let content = String::from_utf8(bytes)
        .map_err(|error| ManifestError::InvalidYaml(format!("manifest is not UTF-8: {error}")))?;
    let mut lines = content.lines();
    if lines.next().map(str::trim) != Some("---") {
        return Err(ManifestError::MissingFrontmatter);
    }

    let mut yaml = String::new();
    let mut closed = false;
    for line in lines {
        if line.trim() == "---" {
            closed = true;
            break;
        }
        if yaml.len().saturating_add(line.len()).saturating_add(1) > MAX_FRONTMATTER_BYTES {
            return Err(ManifestError::FrontmatterTooLarge);
        }
        yaml.push_str(line);
        yaml.push('\n');
    }
    if !closed {
        return Err(ManifestError::UnterminatedFrontmatter);
    }

    let raw: RawManifest = serde_yaml::from_str(&yaml)
        .map_err(|error| ManifestError::InvalidYaml(error.to_string()))?;
    // Touch the optional extension map deliberately: arbitrary YAML values are
    // parsed as inert data and never interpreted as instructions.
    let _metadata = raw.metadata;
    let name = raw
        .name
        .ok_or_else(|| ManifestError::InvalidName("field is required".into()))?;
    let description = raw
        .description
        .ok_or_else(|| ManifestError::InvalidDescription("field is required".into()))?;

    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || name.starts_with('-')
        || name.ends_with('-')
        || name.contains("--")
    {
        return Err(ManifestError::InvalidName(
            "use 1–64 lowercase letters, digits, and single hyphens".into(),
        ));
    }
    if description.trim().is_empty()
        || description.len() > 1024
        || description.chars().any(char::is_control)
    {
        return Err(ManifestError::InvalidDescription(
            "must contain 1–1024 printable characters".into(),
        ));
    }

    Ok(ValidatedManifest {
        name,
        description,
        license: raw.license,
        compatibility: raw.compatibility,
        allowed_tools: raw.allowed_tools,
        source_path: path.to_path_buf(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

    fn temp_manifest(content: &str) -> PathBuf {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("skilldock-manifest-{}-{id}.md", std::process::id()));
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn accepts_valid_manifest_and_optional_fields() {
        let path = temp_manifest("---\nname: code-review\ndescription: Review code safely\nlicense: MIT\nallowed-tools: Read, Grep\n---\n# Instructions\n");
        let parsed = validate_manifest(&path).unwrap();
        assert_eq!(parsed.name, "code-review");
        assert_eq!(parsed.description, "Review code safely");
        assert_eq!(parsed.license.as_deref(), Some("MIT"));
        assert_eq!(parsed.allowed_tools.as_deref(), Some("Read, Grep"));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_invalid_name() {
        let path = temp_manifest("---\nname: Bad_Name\ndescription: Invalid name test\n---\n");
        assert!(matches!(
            validate_manifest(&path),
            Err(ManifestError::InvalidName(_))
        ));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_missing_closing_delimiter() {
        let path = temp_manifest("---\nname: valid-name\ndescription: Missing close\n");
        assert!(matches!(
            validate_manifest(&path),
            Err(ManifestError::UnterminatedFrontmatter)
        ));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn rejects_missing_description() {
        let path = temp_manifest("---\nname: valid-name\n---\n");
        assert!(matches!(
            validate_manifest(&path),
            Err(ManifestError::InvalidDescription(_))
        ));
        fs::remove_file(path).unwrap();
    }
}
