mod config;

use anyhow::Result;
use clap::Parser;
use pkgview_core::{Package, ManagerBox};
use std::time::Duration;

#[derive(Parser)]
#[command(name = "pkgview", version, about = "Universal package manager viewer")]
struct Cli {
    /// Per-manager timeout in seconds
    #[arg(long, default_value = "15")]
    timeout: u64,
}

fn all_managers() -> Vec<ManagerBox> {
    vec![
        Box::new(pkgview_brew::Brew),
        Box::new(pkgview_cargo::Cargo),
    ]
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let cfg = config::Config::load().unwrap_or_default();

    let timeout = Duration::from_secs(
        if cli.timeout != 15 { cli.timeout } else { cfg.timeout.unwrap_or(cli.timeout) }
    );

    let packages = collect_packages(&cfg, timeout).await?;

    let mut out = String::new();
    for pkg in &packages {
        let desc = pkg.description.as_deref().unwrap_or("");
        out.push_str(&format!("{}\t{}\t{}\t{}\n", pkg.manager, pkg.name, pkg.version, desc));
    }

    let tmp = std::env::temp_dir().join("pkgview.tsv");
    let _ = std::fs::write(&tmp, &out);

    print!("{out}");
    Ok(())
}

async fn collect_packages(cfg: &config::Config, timeout: Duration) -> Result<Vec<Package>> {
    let managers: Vec<ManagerBox> = all_managers()
        .into_iter()
        .filter(|m| {
            let name = m.name().to_string();
            !cfg.skip.contains(&name) && m.is_available()
        })
        .collect();

    if managers.is_empty() {
        return Ok(Vec::new());
    }

    let mut handles = Vec::new();
    for mgr in managers {
        let timeout = timeout;
        handles.push(tokio::spawn(async move {
            let result = tokio::time::timeout(timeout, mgr.list_packages()).await;
            match result {
                Ok(Ok(pkgs)) => pkgs,
                Ok(Err(_)) => Vec::new(),
                Err(_) => Vec::new(),
            }
        }));
    }

    let mut all_packages = Vec::new();
    for handle in handles {
        let pkgs = handle.await?;
        all_packages.extend(pkgs);
    }

    all_packages.sort_by(|a, b| {
        a.manager.cmp(&b.manager).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(all_packages)
}
