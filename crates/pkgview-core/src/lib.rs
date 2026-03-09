use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

// ── Package ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub manager: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl Package {
    pub fn new(name: impl Into<String>, version: impl Into<String>, manager: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            manager: manager.into(),
            description: None,
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }
}

// ── Trait ──

pub type ManagerBox = Box<dyn PackageManager + Send + Sync>;

#[async_trait]
pub trait PackageManager {
    fn name(&self) -> &str;
    fn is_available(&self) -> bool;
    async fn list_packages(&self) -> Result<Vec<Package>>;
}

// ── Helpers ──

pub async fn run_command(cmd: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(cmd)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("{cmd} failed: {stderr}");
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

pub fn check_binary(name: &str) -> bool {
    which::which(name).is_ok()
}
