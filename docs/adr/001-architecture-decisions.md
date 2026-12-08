# SANAD-DNS Architecture Decision Records

## ADR-001: Project Structure

**Date**: 2026-12-08
**Status**: Accepted

### Context

SANAD-DNS requires a modular, maintainable architecture that supports:
- Independent development of DNS engine components
- Parallel work streams (protocol, filtering, caching, API)
- Clear separation of concerns
- Testability and benchmarking

### Decision

Adopt a **Cargo Workspace** structure with:
- **Apps**: `sanadd` (daemon), `sanad-cli` (CLI), `sanad-migrate` (import utility)
- **Crates**: 10 library crates for core functionality
- **Clear boundaries**: DNS engine cannot depend on management API

### Consequences

- Each crate can be developed and tested independently
- Dependencies are explicit and auditable
- Build times optimized through parallel compilation
- No circular dependencies possible

---

## ADR-002: DNS Protocol Implementation

**Date**: 2026-12-08
**Status**: Accepted

### Context

AdGuard Home supports multiple DNS protocols (UDP, TCP, DoH, DoT, DoQ). SANAD-DNS must maintain compatibility while improving performance.

### Decision

Use **Hickory DNS** (v0.26) as the foundation for DNS protocol implementation:
- UDP/TCP: Native Hickory support
- DoH: HTTPS listener with Hickory backend
- DoT: TLS 1.3 via Rustls
- DoQ: QUIC via Quinn (when needed)

### Rationale

- Hickory is actively maintained and Rust-native
- No OpenSSL dependency (uses Rustls)
- Supports DNSSEC validation
- Async/await compatible with Tokio

### Consequences

- DNSCrypt requires separate implementation (not in Hickory)
- Recursive resolver is experimental in Hickory; start with Forwarding Resolver

---

## ADR-003: Filter Engine Architecture

**Date**: 2026-12-08
**Status**: Accepted

### Context

AdGuard Home uses Go's `urlfilter` library for rule matching. SANAD-DNS needs equivalent or better performance with lower memory usage.

### Decision

Implement a **hybrid filter indexing** approach:

| Rule Type | Data Structure | Rationale |
|-----------|---------------|-----------|
| Exact domain | FST (Finite State Transducer) | O(1) lookup, compressed storage |
| Domain suffix | Reversed-label Trie | Efficient subdomain matching |
| Wildcard rules | Compiled matcher | No full-list scanning |
| Regex rules | Rust Regex automata | Linear-time, no backtracking |
| IP/CIDR | Patricia/Radix Trie | Depth-proportional lookup |
| Static huge lists | Binary Fuse + exact index | Probabilistic prefilter + verification |
| Dynamic overrides | Mutable overlay | Fast small updates |

### Consequences

- Binary Fuse is probabilistic; must verify positive matches against exact index
- Exception rules remain in separate exact index for priority correctness
- Filter snapshots are immutable; updates use ArcSwap for atomic reloading

---

## ADR-004: Caching Strategy

**Date**: 2026-12-08
**Status**: Accepted

### Context

DNS caching must respect TTL, support negative caching, and handle serve-stale scenarios (RFC 8767).

### Decision

Implement **TTL-aware concurrent cache** with:
- **S3-FIFO** eviction policy (reduces expensive evictions)
- **W-TinyLFU** admission control (improves hit rate for new entries)
- **Sharded cache** (reduces lock contention)
- **ArcSwap** for atomic snapshot updates
- **Serve-Stale** support (RFC 8767) for upstream failures

### Cache Key Structure

```
DNSCacheKey {
    qname,
    qtype,
    qclass,
    upstream_view,
    dnssec_flags,
    ecs_context,
    policy_context
}
```

### Consequences

- Cache keys include policy context to prevent cross-client leakage
- Negative caching supported for NXDOMAIN responses
- Serve-Stale is optional and respects original TTL limits

---

## ADR-005: Security Model

**Date**: 2026-12-08
**Status**: Accepted

### Context

SANAD-DNS must provide security beyond transport encryption (TLS/DoH/DoQ).

### Decision

Implement **layered security**:

1. **Transport Encryption**: TLS 1.3 via Rustls (no OpenSSL)
2. **DNSSEC Validation**: Independent of transport encryption
3. **Cache Poisoning Protection**: Response matching, DNS IDs, port validation
4. **Rate Limiting**: Query rate, connection limits, DoQ stream limits
5. **DNS Rebinding Protection**: Policy-based filtering of private IPs
6. **API Security**: Strong authentication, CSRF protection, restricted admin interface
7. **Supply Chain Security**: SBOM, signed releases, dependency auditing

### Consequences

- No custom cryptography written from scratch
- TLS 1.3 is default; TLS 1.2 available for compatibility
- DNSSEC failure behavior is configurable and documented

---

## ADR-006: Privacy Policy

**Date**: 2026-12-08
**Status**: Accepted

### Context

SANAD-DNS must be sovereign and privacy-first.

### Decision

**Default privacy policy**:
- No mandatory telemetry
- No analytics outside local network
- No domain names sent to external classification services without consent
- Query log retention configurable by admin
- Option to disable query log entirely
- No passwords or TLS keys logged
- No WHOIS or cloud APIs for device identification

### Consequences

- All features work offline
- No external dependencies for core functionality
- User data never leaves the local network unless explicitly configured

---

## ADR-007: Migration Strategy

**Date**: 2026-12-08
**Status**: Accepted

### Context

Users need to migrate from AdGuard Home to SANAD-DNS without losing configuration.

### Decision

Implement **AdGuardHome.yaml compatibility**:
- Parse AdGuard Home configuration format
- Convert to SANAD-DNS native format
- Preserve all settings (filters, clients, DNS settings, etc.)
- Provide migration utility (`sanad-migrate`)

### Consequences

- Drop-in replacement for existing AdGuard Home installations
- Configuration validation before applying changes
- Rollback support via configuration versioning

---

## ADR-008: Build and Deployment

**Date**: 2026-12-08
**Status**: Accepted

### Context

SANAD-DNS must be buildable on multiple platforms including Android.

### Decision

**Target platforms**:
- Linux ARM64 (aarch64-unknown-linux-gnu)
- Linux x86_64 (x86_64-unknown-linux-gnu)
- Android (via cross-compilation with NDK)

**Build requirements**:
- Rust stable toolchain
- Cargo workspace
- No OpenSSL dependency (Rustls only)
- Static linking where possible

### Consequences

- Android builds require NDK setup
- Cross-compilation tested in CI/CD
- Release binaries are self-contained

---

## ADR-009: Testing Strategy

**Date**: 2026-12-08
**Status**: Accepted

### Context

SANAD-DNS must prove functional equivalence with AdGuard Home and demonstrate performance improvements.

### Decision

**Differential Testing Lab**:
- AdGuard Home (Go) on port 5353
- SANAD-DNS (Rust) on port 5354
- Identical DNS query corpus
- Compare RCODE, RRsets, filtering decisions, TTL rules

**Performance metrics**:
- QPS (queries per second)
- P50, P95, P99 latency
- RSS memory usage
- Cache hit rate
- Filter compilation time
- Reload time

### Consequences

- No performance claims without baseline comparison
- All tests run on same hardware, same rules, same queries
- Transaction IDs and response times are not compared literally

---

## ADR-010: Repository Structure

**Date**: 2026-12-08
**Status**: Accepted

### Context

SANAD-DNS requires a clean, auditable repository structure.

### Decision

```
SANAD-DNS/
├── apps/                 # Binary applications
├── crates/               # Library crates (10 core modules)
├── tests/                # Integration and compatibility tests
├── benchmarks/           # Performance benchmarks
├── configs/              # Configuration examples
├── scripts/              # Build and deployment scripts
├── docs/                 # Documentation
│   ├── architecture/     # Architecture decisions
│   ├── adr/              # Architecture Decision Records
│   ├── threat-model/     # Security threat model
│   ├── migration/        # Migration guides
│   └── api/              # API documentation
├── web/admin-ui/         # Web interface (preserved from AdGuard Home)
├── reference/            # AdGuard Home v1.0.1 source (locked)
├── .github/workflows/    # CI/CD automation
├── Cargo.toml            # Workspace definition
├── Cargo.lock            # Dependency lockfile
├── deny.toml             # Security audit configuration
├── rust-toolchain.toml   # Rust toolchain specification
├── LICENSE               # GPL-3.0-or-later
└── README.md             # Project overview
```

### Consequences

- Reference source is locked and cannot be modified by agents
- All changes are auditable through Git history
- Clear separation between source, tests, docs, and automation

---

## Summary

These ADRs establish the foundation for SANAD-DNS development. All decisions are:
- **Documented**: Each decision has context, rationale, and consequences
- **Auditable**: Tracked in Git with timestamps
- **Reversible**: Can be revisited as requirements evolve

**Next**: Implementation begins with P3 (Configuration & API Compatibility).
