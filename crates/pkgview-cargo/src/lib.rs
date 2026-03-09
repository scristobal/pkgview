use pkgview_core::{Package, PackageManager, run_command, check_binary};
use anyhow::Result;
use async_trait::async_trait;

pub struct Cargo;

#[async_trait]
impl PackageManager for Cargo {
    fn name(&self) -> &str { "cargo" }

    fn is_available(&self) -> bool { check_binary("cargo") }

    async fn list_packages(&self) -> Result<Vec<Package>> {
        let output = run_command("cargo", &["install", "--list"]).await?;
        let mut packages = Vec::new();
        for line in output.lines() {
            if !line.starts_with(' ') && !line.is_empty() {
                let line = line.trim_end_matches(':');
                let parts: Vec<&str> = line.splitn(2, ' ').collect();
                if parts.len() == 2 {
                    let name = parts[0];
                    let version = parts[1].trim_start_matches('v');
                    packages.push(Package::new(name, version, "cargo"));
                }
            }
        }
        Ok(packages)
    }
}
