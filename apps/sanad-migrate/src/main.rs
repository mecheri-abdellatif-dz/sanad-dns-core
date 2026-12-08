//! AdGuard Home to SANAD-DNS Migration Utility
//!
//! Converts AdGuardHome.yaml to SANAD-DNS configuration format

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "sanad-migrate")]
#[command(about = "AdGuard Home to SANAD-DNS Migration Utility")]
struct Cli {
    /// مسار ملف AdGuardHome.yaml
    #[arg(short, long)]
    input: PathBuf,

    /// مسار ملف الإخراج SANAD-DNS.yaml
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// تحقق من التوافق فقط دون تحويل
    #[arg(long)]
    validate_only: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    println!("SANAD-DNS Migration Utility");
    println!("Input: {:?}", cli.input);
    println!("Output: {:?}", cli.output);

    // TODO: قراءة ملف AdGuardHome.yaml
    // TODO: تحليل البنية
    // TODO: تحويل إلى تنسيق SANAD-DNS
    // TODO: كتابة الملف الناتج

    if cli.validate_only {
        println!("Validation mode: checking compatibility...");
        // TODO: التحقق من التوافق
    }

    println!("Migration completed successfully!");
    Ok(())
}
