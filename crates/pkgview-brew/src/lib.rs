use pkgview_core::{Package, PackageManager, run_command, check_binary};
use anyhow::Result;
use async_trait::async_trait;

pub struct Brew;

#[async_trait]
impl PackageManager for Brew {
    fn name(&self) -> &str { "brew" }

    fn is_available(&self) -> bool { check_binary("brew") }

    async fn list_packages(&self) -> Result<Vec<Package>> {
        let output = run_command("brew", &["info", "--installed", "--json=v2"]).await?;
        let parsed: serde_json::Value = serde_json::from_str(&output)?;

        let mut packages = Vec::new();

        // Formulae
        if let Some(formulae) = parsed.get("formulae").and_then(|f| f.as_array()) {
            for formula in formulae {
                let name = formula.get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let version = formula.get("versions")
                    .and_then(|v| v.get("stable"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                let desc = formula.get("desc")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                if !name.is_empty() {
                    let mut pkg = Package::new(name, version, "brew");
                    if let Some(d) = desc {
                        pkg = pkg.with_description(d);
                    }
                    packages.push(pkg);
                }
            }
        }

        // Casks
        if let Some(casks) = parsed.get("casks").and_then(|c| c.as_array()) {
            for cask in casks {
                let token = cask.get("token")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let version = cask.get("version")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                let desc = cask.get("desc")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                if !token.is_empty() {
                    let mut pkg = Package::new(token, version, "brew-cask");
                    if let Some(d) = desc {
                        pkg = pkg.with_description(d);
                    }
                    packages.push(pkg);
                }
            }
        }

        Ok(packages)
    }
}
