//! Shared domain model for SkillDock.
//!
//! Imported skill content is untrusted. This crate deliberately provides no
//! API for executing scripts or commands found inside skill packages.

pub mod discovery;
pub mod inspection;
pub mod metadata;
pub mod scanner;

pub use discovery::{discover, DiscoveredSkill, DiscoveryReport, DiscoveryWarning};
pub use inspection::{inspect_skill, InspectionError, SkillInspection};
pub use metadata::{validate_manifest, ManifestError, ValidatedManifest};
pub use scanner::{scan_skill_directory, FindingSeverity, ScanReport, SecurityFinding};

use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentId {
    ClaudeCode,
    Codex,
    GeminiCli,
    Cursor,
    OpenCode,
}

impl AgentId {
    pub const ALL: [Self; 5] = [
        Self::ClaudeCode,
        Self::Codex,
        Self::GeminiCli,
        Self::Cursor,
        Self::OpenCode,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Codex => "codex",
            Self::GeminiCli => "gemini-cli",
            Self::Cursor => "cursor",
            Self::OpenCode => "opencode",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "claude" | "claude-code" => Some(Self::ClaudeCode),
            "codex" => Some(Self::Codex),
            "gemini" | "gemini-cli" => Some(Self::GeminiCli),
            "cursor" => Some(Self::Cursor),
            "opencode" | "open-code" => Some(Self::OpenCode),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InstallScope {
    User,
    Project,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillMetadata {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillSource {
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallPlan {
    pub agent: AgentId,
    pub scope: InstallScope,
    pub source: SkillSource,
    pub destination: PathBuf,
    pub replaces_existing: bool,
}

#[derive(Debug, Error)]
pub enum SkillDockError {
    #[error("invalid skill metadata: {0}")]
    InvalidMetadata(String),
    #[error("unsupported agent: {0}")]
    UnsupportedAgent(String),
    #[error("unsafe filesystem path: {0}")]
    UnsafePath(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Adapter contract. Implementations must only inspect and plan paths here;
/// actual writes belong to a separately reviewed installation engine.
pub trait AgentAdapter: Send + Sync {
    fn agent_id(&self) -> AgentId;
    fn skill_directory(
        &self,
        scope: InstallScope,
        project_root: Option<&std::path::Path>,
    ) -> Result<PathBuf, SkillDockError>;
    fn plan_install(
        &self,
        source: SkillSource,
        scope: InstallScope,
        project_root: Option<&std::path::Path>,
    ) -> Result<InstallPlan, SkillDockError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_initial_agent_ids_are_stable_and_unique() {
        let ids: Vec<_> = AgentId::ALL.iter().map(|id| id.as_str()).collect();
        assert_eq!(ids.len(), 5);
        for (index, id) in ids.iter().enumerate() {
            assert!(!ids[..index].contains(id));
        }
    }

    #[test]
    fn agent_names_parse_without_ambiguity() {
        for agent in AgentId::ALL {
            assert_eq!(AgentId::from_str(agent.as_str()), Some(agent));
        }
    }

    #[test]
    fn install_scope_is_explicit() {
        assert_ne!(InstallScope::User, InstallScope::Project);
    }
}
