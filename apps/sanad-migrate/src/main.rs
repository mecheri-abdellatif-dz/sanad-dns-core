//! SANAD-DNS Migration Tool
//!
//! Migrates AdGuard Home configuration to SANAD-DNS format.

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use tracing::{info, warn};

use config_engine::{ConfigLoader, SanadConfig};

#[derive(Parser, Debug)]
#[command(
    name = "sanad-migrate",
    version,
    about = "Migrate AdGuard Home config to SANAD-DNS"
)]
struct Args {
    /// Input AdGuard Home config file
    #[arg(short, long)]
    input: PathBuf,

    /// Output SANAD-DNS config file
    #[arg(short, long, default_value = "sanad.yaml")]
    output: PathBuf,

    /// Dry run (don't write output)
    #[arg(long)]
    dry_run: bool,

    /// Force overwrite output file
    #[arg(short, long)]
    force: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    let level: tracing_subscriber::filter::LevelFilter = if args.verbose {
        "debug".parse().unwrap()
    } else {
        "info".parse().unwrap()
    };
    tracing_subscriber::fmt().with_max_level(level).init();

    info!("SANAD-DNS Migration Tool v{}", env!("CARGO_PKG_VERSION"));

    // Check input file exists
    if !args.input.exists() {
        anyhow::bail!("Input file not found: {}", args.input.display());
    }

    // Check output file
    if args.output.exists() && !args.force {
        anyhow::bail!(
            "Output file exists (use --force to overwrite): {}",
            args.output.display()
        );
    }

    // Load AdGuard Home config
    info!("Loading AdGuard Home config from {}", args.input.display());
    let loader = ConfigLoader::new();
    let config = loader
        .load(args.input.to_str().unwrap())
        .await
        .context("Failed to load AdGuard Home config")?;

    info!("Configuration loaded successfully");
    print_migration_summary(&config);

    // Validate
    let validator = config_engine::ConfigValidator::new();
    validator
        .validate(&config)
        .context("Configuration validation failed")?;

    if args.dry_run {
        info!("Dry run complete - no output written");
        return Ok(());
    }

    // Write SANAD-DNS config
    info!("Writing SANAD-DNS config to {}", args.output.display());
    let yaml = serde_yaml::to_string(&config)?;
    std::fs::write(&args.output, yaml).context("Failed to write output file")?;

    info!("Migration completed successfully!");
    info!("Output written to: {}", args.output.display());

    Ok(())
}

fn print_migration_summary(config: &SanadConfig) {
    println!("\n=== Migration Summary ===");
    println!("DNS:");
    println!(
        "  Listen: {}:{}",
        config.dns.listen_address, config.dns.port
    );
    println!("  Upstreams: {}", config.dns.upstream_servers.len());
    for upstream in &config.dns.upstream_servers {
        println!("    - {} ({})", upstream.address, upstream.protocol);
    }
    println!("  Cache: {} MB", config.dns.cache_size_mb);
    println!("  DNSSEC: {}", config.dns.enable_dnssec);
    println!("  DoH: {}", config.dns.enable_doh);
    println!("  DoT: {}", config.dns.enable_dot);
    println!("  DoQ: {}", config.dns.enable_doq);

    println!("\nFiltering:");
    println!("  Enabled: {}", config.filtering.enabled);
    println!("  Protection: {}", config.filtering.protection);
    println!("  Custom rules: {}", config.filtering.custom_rules.len());
    println!("  Filter lists: {}", config.filtering.filter_lists.len());
    for list in &config.filtering.filter_lists {
        println!(
            "    - {} ({})",
            list.name,
            if list.enabled { "enabled" } else { "disabled" }
        );
    }

    println!("\nClients: {}", config.clients.len());
    for client in &config.clients {
        println!("  - {} ({} identifiers)", client.name, client.ids.len());
    }

    println!("\nBlocked services: {}", config.blocked_services.len());
    for service in &config.blocked_services {
        println!("  - {} ({} domains)", service.name, service.domains.len());
    }

    println!(
        "\nQuery log: {}",
        if config.query_log.enabled {
            "enabled"
        } else {
            "disabled"
        }
    );
    println!("  Path: {}", config.query_log.path);
    println!("  Retention: {} days", config.query_log.retention_days);

    println!(
        "\nStatistics: {}",
        if config.statistics.enabled {
            "enabled"
        } else {
            "disabled"
        }
    );

    println!("\n========================\n");
}
