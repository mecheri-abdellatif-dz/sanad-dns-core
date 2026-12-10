//! SANAD-DNS Command Line Interface

use anyhow::Result;
use clap::{Parser, Subcommand};
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;
use tracing::info;

use config_engine::SanadConfig;

#[derive(Parser, Debug)]
#[command(name = "sanad-cli", version, about = "SANAD-DNS CLI")]
struct Args {
    /// Management API URL
    #[arg(short, long, default_value = "http://localhost:8080")]
    api_url: String,

    /// API token (if authentication enabled)
    #[arg(long, env = "SANAD_API_TOKEN")]
    api_token: Option<String>,

    /// Timeout in seconds
    #[arg(long, default_value = "30")]
    timeout: u64,

    /// Output format (json, table, yaml)
    #[arg(short, long, default_value = "table")]
    format: String,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Show server status
    Status,

    /// Show statistics
    Stats {
        /// Show cache stats
        #[arg(long)]
        cache: bool,
        /// Show filter stats
        #[arg(long)]
        filter: bool,
        /// Show resolver stats
        #[arg(long)]
        resolver: bool,
    },

    /// Configuration management
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Filter list management
    FilterList {
        #[command(subcommand)]
        action: FilterListAction,
    },

    /// Custom rule management
    Rule {
        #[command(subcommand)]
        action: RuleAction,
    },

    /// Client management
    Client {
        #[command(subcommand)]
        action: ClientAction,
    },

    /// Query log
    QueryLog {
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long)]
        offset: Option<usize>,
        #[arg(long)]
        client_ip: Option<String>,
        #[arg(long)]
        domain: Option<String>,
        #[arg(long)]
        export: bool,
    },

    /// Cache management
    Cache {
        #[command(subcommand)]
        action: CacheAction,
    },

    /// Test DNS resolution
    Resolve {
        domain: String,
        #[arg(short, long, default_value = "A")]
        qtype: String,
        #[arg(short, long)]
        server: Option<String>,
    },

    /// Reload configuration
    Reload,
}

#[derive(Subcommand, Debug)]
enum ConfigAction {
    Get,
    Set { file: String },
    Validate { file: String },
}

#[derive(Subcommand, Debug)]
enum FilterListAction {
    List,
    Add { name: String, url: String },
    Remove { name: String },
    Enable { name: String },
    Disable { name: String },
    Update { name: String },
}

#[derive(Subcommand, Debug)]
enum RuleAction {
    List,
    Add { pattern: String, action: String },
    Remove { index: usize },
}

#[derive(Subcommand, Debug)]
enum ClientAction {
    List,
    Add { name: String, ids: Vec<String> },
    Remove { name: String },
}

#[derive(Subcommand, Debug)]
enum CacheAction {
    Stats,
    Clear,
    Prefetch { domains: Vec<String> },
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let client = Client::builder()
        .timeout(Duration::from_secs(args.timeout))
        .build()?;

    let mut headers = reqwest::header::HeaderMap::new();
    if let Some(token) = args.api_token {
        headers.insert("Authorization", format!("Bearer {}", token).parse()?);
    }

    match args.command {
        Command::Status => cmd_status(&client, &args.api_url, &headers).await,
        Command::Stats {
            cache,
            filter,
            resolver,
        } => cmd_stats(&client, &args.api_url, &headers, cache, filter, resolver).await,
        Command::Config { action } => cmd_config(&client, &args.api_url, &headers, action).await,
        Command::FilterList { action } => {
            cmd_filter_list(&client, &args.api_url, &headers, action).await
        }
        Command::Rule { action } => cmd_rule(&client, &args.api_url, &headers, action).await,
        Command::Client { action } => cmd_client(&client, &args.api_url, &headers, action).await,
        Command::QueryLog {
            limit,
            offset,
            client_ip,
            domain,
            export,
        } => {
            cmd_query_log(
                &client,
                &args.api_url,
                &headers,
                limit,
                offset,
                client_ip,
                domain,
                export,
            )
            .await
        }
        Command::Cache { action } => cmd_cache(&client, &args.api_url, &headers, action).await,
        Command::Resolve {
            domain,
            qtype,
            server,
        } => cmd_resolve(&client, &args.api_url, &headers, domain, qtype, server).await,
        Command::Reload => cmd_reload(&client, &args.api_url, &headers).await,
    }
}

async fn request(
    client: &Client,
    url: &str,
    headers: &reqwest::header::HeaderMap,
    method: reqwest::Method,
    body: Option<Value>,
) -> Result<Value> {
    let mut req = client.request(method, url);
    req = req.headers(headers.clone());
    if let Some(body) = body {
        req = req.json(&body);
    }

    let resp = req.send().await?;
    let status = resp.status();
    let text = resp.text().await?;

    if !status.is_success() {
        anyhow::bail!("API error {}: {}", status, text);
    }

    if text.is_empty() {
        Ok(Value::Null)
    } else {
        Ok(serde_json::from_str(&text)?)
    }
}

async fn cmd_status(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
) -> Result<()> {
    let resp = request(
        client,
        &format!("{}/api/v1/health", api_url),
        headers,
        reqwest::Method::GET,
        None,
    )
    .await?;
    print_output(&resp, "table")?;
    Ok(())
}

async fn cmd_stats(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
    cache: bool,
    filter: bool,
    resolver: bool,
) -> Result<()> {
    let endpoint = if cache {
        "stats/cache"
    } else if filter {
        "stats/filter"
    } else if resolver {
        "stats/resolver"
    } else {
        "stats"
    };

    let resp = request(
        client,
        &format!("{}/api/v1/{}", api_url, endpoint),
        headers,
        reqwest::Method::GET,
        None,
    )
    .await?;
    print_output(&resp, "table")?;
    Ok(())
}

async fn cmd_config(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
    action: ConfigAction,
) -> Result<()> {
    match action {
        ConfigAction::Get => {
            let resp = request(
                client,
                &format!("{}/api/v1/config", api_url),
                headers,
                reqwest::Method::GET,
                None,
            )
            .await?;
            print_output(&resp, "yaml")?;
        }
        ConfigAction::Set { file } => {
            let content = std::fs::read_to_string(file)?;
            let config: SanadConfig = serde_yaml::from_str(&content)?;
            request(
                client,
                &format!("{}/api/v1/config", api_url),
                headers,
                reqwest::Method::PUT,
                Some(serde_json::to_value(config)?),
            )
            .await?;
            info!("Configuration updated");
        }
        ConfigAction::Validate { file } => {
            let content = std::fs::read_to_string(file)?;
            let config: SanadConfig = serde_yaml::from_str(&content)?;
            let validator = config_engine::ConfigValidator::new();
            validator.validate(&config)?;
            info!("Configuration is valid");
        }
    }
    Ok(())
}

async fn cmd_filter_list(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
    action: FilterListAction,
) -> Result<()> {
    match action {
        FilterListAction::List => {
            let resp = request(
                client,
                &format!("{}/api/v1/filter-lists", api_url),
                headers,
                reqwest::Method::GET,
                None,
            )
            .await?;
            print_output(&resp, "table")?;
        }
        FilterListAction::Add { name, url } => {
            let body = serde_json::json!({ "name": name, "url": url, "enabled": true });
            request(
                client,
                &format!("{}/api/v1/filter-lists", api_url),
                headers,
                reqwest::Method::POST,
                Some(body),
            )
            .await?;
            info!("Filter list added");
        }
        FilterListAction::Remove { name } => {
            request(
                client,
                &format!("{}/api/v1/filter-lists/{}", api_url, name),
                headers,
                reqwest::Method::DELETE,
                None,
            )
            .await?;
            info!("Filter list removed");
        }
        FilterListAction::Enable { name } => {
            request(
                client,
                &format!("{}/api/v1/filter-lists/{}/enable", api_url, name),
                headers,
                reqwest::Method::POST,
                None,
            )
            .await?;
            info!("Filter list enabled");
        }
        FilterListAction::Disable { name } => {
            request(
                client,
                &format!("{}/api/v1/filter-lists/{}/disable", api_url, name),
                headers,
                reqwest::Method::POST,
                None,
            )
            .await?;
            info!("Filter list disabled");
        }
        FilterListAction::Update { name } => {
            request(
                client,
                &format!("{}/api/v1/filter-lists/{}/update", api_url, name),
                headers,
                reqwest::Method::POST,
                None,
            )
            .await?;
            info!("Filter list updated");
        }
    }
    Ok(())
}

async fn cmd_rule(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
    action: RuleAction,
) -> Result<()> {
    match action {
        RuleAction::List => {
            let resp = request(
                client,
                &format!("{}/api/v1/custom-rules", api_url),
                headers,
                reqwest::Method::GET,
                None,
            )
            .await?;
            print_output(&resp, "table")?;
        }
        RuleAction::Add { pattern, action } => {
            let body = serde_json::json!({ "pattern": pattern, "action": action });
            request(
                client,
                &format!("{}/api/v1/custom-rules", api_url),
                headers,
                reqwest::Method::POST,
                Some(body),
            )
            .await?;
            info!("Rule added");
        }
        RuleAction::Remove { index } => {
            request(
                client,
                &format!("{}/api/v1/custom-rules/{}", api_url, index),
                headers,
                reqwest::Method::DELETE,
                None,
            )
            .await?;
            info!("Rule removed");
        }
    }
    Ok(())
}

async fn cmd_client(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
    action: ClientAction,
) -> Result<()> {
    match action {
        ClientAction::List => {
            let resp = request(
                client,
                &format!("{}/api/v1/clients", api_url),
                headers,
                reqwest::Method::GET,
                None,
            )
            .await?;
            print_output(&resp, "table")?;
        }
        ClientAction::Add { name, ids } => {
            let body = serde_json::json!({ "name": name, "ids": ids });
            request(
                client,
                &format!("{}/api/v1/clients", api_url),
                headers,
                reqwest::Method::POST,
                Some(body),
            )
            .await?;
            info!("Client added");
        }
        ClientAction::Remove { name } => {
            request(
                client,
                &format!("{}/api/v1/clients/{}", api_url, name),
                headers,
                reqwest::Method::DELETE,
                None,
            )
            .await?;
            info!("Client removed");
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn cmd_query_log(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
    limit: Option<usize>,
    offset: Option<usize>,
    client_ip: Option<String>,
    domain: Option<String>,
    export: bool,
) -> Result<()> {
    let mut url = format!("{}/api/v1/query-log", api_url);
    if export {
        url.push_str("/export");
    }

    let mut params = Vec::new();
    if let Some(l) = limit {
        params.push(format!("limit={}", l));
    }
    if let Some(o) = offset {
        params.push(format!("offset={}", o));
    }
    if let Some(c) = client_ip {
        params.push(format!("client_ip={}", c));
    }
    if let Some(d) = domain {
        params.push(format!("domain={}", d));
    }

    if !params.is_empty() {
        url.push('?');
        url.push_str(&params.join("&"));
    }

    let resp = request(client, &url, headers, reqwest::Method::GET, None).await?;

    if export {
        if let Some(csv) = resp.as_str() {
            print!("{}", csv);
        }
    } else {
        print_output(&resp, "table")?;
    }

    Ok(())
}

async fn cmd_cache(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
    action: CacheAction,
) -> Result<()> {
    match action {
        CacheAction::Stats => {
            let resp = request(
                client,
                &format!("{}/api/v1/cache/stats", api_url),
                headers,
                reqwest::Method::GET,
                None,
            )
            .await?;
            print_output(&resp, "table")?;
        }
        CacheAction::Clear => {
            request(
                client,
                &format!("{}/api/v1/cache/clear", api_url),
                headers,
                reqwest::Method::POST,
                None,
            )
            .await?;
            info!("Cache cleared");
        }
        CacheAction::Prefetch { domains } => {
            let body = serde_json::json!({ "domains": domains });
            request(
                client,
                &format!("{}/api/v1/cache/prefetch", api_url),
                headers,
                reqwest::Method::POST,
                Some(body),
            )
            .await?;
            info!("Cache prefetch queued");
        }
    }
    Ok(())
}

async fn cmd_resolve(
    _client: &Client,
    _api_url: &str,
    _headers: &reqwest::header::HeaderMap,
    domain: String,
    qtype: String,
    _server: Option<String>,
) -> Result<()> {
    // This would be a direct DNS query, not via API
    info!("Resolving {} {}", domain, qtype);
    Ok(())
}

async fn cmd_reload(
    client: &Client,
    api_url: &str,
    headers: &reqwest::header::HeaderMap,
) -> Result<()> {
    request(
        client,
        &format!("{}/api/v1/config/reload", api_url),
        headers,
        reqwest::Method::POST,
        None,
    )
    .await?;
    info!("Configuration reloaded");
    Ok(())
}

fn print_output(value: &Value, format: &str) -> Result<()> {
    match format {
        "json" => println!("{}", serde_json::to_string_pretty(value)?),
        "yaml" => println!("{}", serde_yaml::to_string(value)?),
        "table" => print_table(value)?,
        _ => println!("{}", value),
    }
    Ok(())
}

fn print_table(value: &Value) -> Result<()> {
    // Simple table output for common structures
    if let Some(obj) = value.as_object() {
        for (k, v) in obj {
            println!("{}: {}", k, serde_json::to_string(v)?);
        }
    } else if let Some(arr) = value.as_array() {
        for (i, item) in arr.iter().enumerate() {
            println!("[{}] {}", i, serde_json::to_string(item)?);
        }
    } else {
        println!("{}", value);
    }
    Ok(())
}
