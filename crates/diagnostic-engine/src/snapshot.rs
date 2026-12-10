//! Runtime snapshot capture

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sysinfo::{Disks, Networks, Pid, System};
use uuid::Uuid;

use super::types::{ComponentHealth, ComponentId, Evidence, EvidenceType, SourceLocation};

/// Runtime snapshot of the system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeSnapshot {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub capture_duration_ms: u64,
    pub cpu: CpuSnapshot,
    pub memory: MemorySnapshot,
    pub disks: Vec<DiskSnapshot>,
    pub network: NetworkSnapshot,
    pub process: ProcessSnapshot,
    pub dns_engine: Option<DnsEngineSnapshot>,
    pub components: Vec<ComponentHealth>,
}

impl RuntimeSnapshot {
    pub async fn capture() -> Result<Self> {
        let start = Instant::now();
        let mut sys = System::new_all();
        sys.refresh_all();

        let cpu = CpuSnapshot::capture(&mut sys);
        let memory = MemorySnapshot::capture(&sys);
        let disks = DiskSnapshot::capture_all();
        let network = NetworkSnapshot::capture(&sys);
        let process = ProcessSnapshot::capture(&sys).await;

        Ok(Self {
            id: Uuid::new_v4(),
            timestamp: Utc::now(),
            capture_duration_ms: start.elapsed().as_millis() as u64,
            cpu,
            memory,
            disks,
            network,
            process,
            dns_engine: None,
            components: Vec::new(),
        })
    }

    pub fn with_dns_engine(mut self, snapshot: DnsEngineSnapshot) -> Self {
        self.dns_engine = Some(snapshot);
        self
    }

    pub fn with_components(mut self, components: Vec<ComponentHealth>) -> Self {
        self.components = components;
        self
    }
}

/// CPU snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuSnapshot {
    pub global_usage: f32,
    pub per_core: Vec<f32>,
    pub load_average: LoadAverage,
    pub context_switches: u64,
    pub interrupts: u64,
}

impl CpuSnapshot {
    fn capture(sys: &mut System) -> Self {
        sys.refresh_cpu();

        let global_usage = sys.global_cpu_info().cpu_usage();
        let per_core: Vec<f32> = sys.cpus().iter().map(|c| c.cpu_usage()).collect();

        Self {
            global_usage,
            per_core,
            load_average: LoadAverage::capture(),
            context_switches: 0,
            interrupts: 0,
        }
    }
}

/// Load average
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadAverage {
    pub one_min: f64,
    pub five_min: f64,
    pub fifteen_min: f64,
}

impl LoadAverage {
    fn capture() -> Self {
        #[cfg(target_os = "linux")]
        {
            if let Ok(content) = std::fs::read_to_string("/proc/loadavg") {
                let parts: Vec<&str> = content.split_whitespace().collect();
                if parts.len() >= 3 {
                    return Self {
                        one_min: parts[0].parse().unwrap_or(0.0),
                        five_min: parts[1].parse().unwrap_or(0.0),
                        fifteen_min: parts[2].parse().unwrap_or(0.0),
                    };
                }
            }
        }
        Self {
            one_min: 0.0,
            five_min: 0.0,
            fifteen_min: 0.0,
        }
    }
}

/// Memory snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySnapshot {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub process_rss: u64,
    pub process_virtual: u64,
}

impl MemorySnapshot {
    fn capture(sys: &System) -> Self {
        Self {
            total_bytes: sys.total_memory(),
            used_bytes: sys.used_memory(),
            available_bytes: sys.available_memory(),
            swap_total: sys.total_swap(),
            swap_used: sys.used_swap(),
            process_rss: 0,
            process_virtual: 0,
        }
    }
}

/// Disk snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskSnapshot {
    pub name: String,
    pub mount_point: String,
    pub total_space: u64,
    pub available_space: u64,
    pub read_bytes: u64,
    pub write_bytes: u64,
}

impl DiskSnapshot {
    fn capture_all() -> Vec<Self> {
        let disks = Disks::new_with_refreshed_list();
        disks
            .iter()
            .map(|d| Self {
                name: d.name().to_string_lossy().to_string(),
                mount_point: d.mount_point().to_string_lossy().to_string(),
                total_space: d.total_space(),
                available_space: d.available_space(),
                read_bytes: 0,
                write_bytes: 0,
            })
            .collect()
    }
}

/// Network snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub interfaces: HashMap<String, NetworkInterface>,
}

impl NetworkSnapshot {
    fn capture(sys: &System) -> Self {
        let mut interfaces = HashMap::new();
        let networks = Networks::new_with_refreshed_list();
        for (name, data) in &networks {
            interfaces.insert(
                name.clone(),
                NetworkInterface {
                    received: data.received(),
                    transmitted: data.transmitted(),
                    packets_received: data.packets_received(),
                    packets_transmitted: data.packets_transmitted(),
                    errors_received: data.errors_on_received(),
                    errors_transmitted: data.errors_on_transmitted(),
                },
            );
        }
        Self { interfaces }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub received: u64,
    pub transmitted: u64,
    pub packets_received: u64,
    pub packets_transmitted: u64,
    pub errors_received: u64,
    pub errors_transmitted: u64,
}

/// Process snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessSnapshot {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_rss: u64,
    pub memory_virtual: u64,
    pub threads: u32,
    pub open_fds: u32,
    pub uptime: Duration,
    pub start_time: DateTime<Utc>,
}

impl ProcessSnapshot {
    async fn capture(sys: &System) -> Self {
        let pid = Pid::from_u32(std::process::id());

        if let Some(process) = sys.process(pid) {
            Self {
                pid: pid.as_u32(),
                name: process.name().to_string(),
                cpu_usage: process.cpu_usage(),
                memory_rss: process.memory(),
                memory_virtual: process.virtual_memory(),
                threads: 0,
                open_fds: 0,
                uptime: Duration::from_secs(process.run_time()),
                start_time: Utc::now() - chrono::Duration::seconds(process.run_time() as i64),
            }
        } else {
            Self {
                pid: pid.as_u32(),
                name: "unknown".to_string(),
                cpu_usage: 0.0,
                memory_rss: 0,
                memory_virtual: 0,
                threads: 0,
                open_fds: 0,
                uptime: Duration::ZERO,
                start_time: Utc::now(),
            }
        }
    }
}

/// DNS Engine specific snapshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsEngineSnapshot {
    pub total_queries: u64,
    pub blocked: u64,
    pub allowed: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub upstream_queries: u64,
    pub upstream_failures: u64,
    pub dnssec_validations: u64,
    pub dnssec_failures: u64,
    pub avg_latency_ms: f64,
    pub cache: CacheSnapshot,
    pub filter: FilterSnapshot,
    pub upstream: Vec<UpstreamSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheSnapshot {
    pub hits: u64,
    pub misses: u64,
    pub insertions: u64,
    pub evictions: u64,
    pub negative_hits: u64,
    pub stale_served: u64,
    pub total_entries: usize,
    pub hit_rate: f64,
    pub memory_usage_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterSnapshot {
    pub total_rules: usize,
    pub exact_domains: usize,
    pub suffix_rules: usize,
    pub regex_rules: usize,
    pub memory_usage_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpstreamSnapshot {
    pub name: String,
    pub protocol: String,
    pub queries: u64,
    pub successes: u64,
    pub failures: u64,
    pub avg_latency_ms: f64,
    pub success_rate: f64,
    pub healthy: bool,
}
