# SANAD-DNS Threat Model

## Executive Summary

SANAD-DNS is a security-critical DNS infrastructure component. This threat model identifies potential threats, attack vectors, and mitigation strategies to ensure the platform remains secure against both network-based and local attacks.

---

## 1. System Overview

### Architecture Components

```
┌─────────────────────────────────────────────────────────────┐
│                     SANAD-DNS System                        │
├─────────────────────────────────────────────────────────────┤
│  Ingress Layer (UDP, TCP, DoH, DoT, DoQ, DNSCrypt)         │
│  Client Identity Engine (IP, IPv6, ClientID, Groups)       │
│  Policy & Filtering Engine (Rules, Priorities, Exceptions) │
│  DNS Cache (TTL, Negative, Serve-Stale)                    │
│  Upstream Router (Health, Selection, Failover)             │
│  Resolver & Security (DNSSEC, Response Validation)         │
│  Response & Observability (Query Log, Metrics, Audit)      │
│  Management Plane (API, Web UI, Config, Updates)           │
└─────────────────────────────────────────────────────────────┘
```

### Trust Boundaries

1. **Network Boundary**: DNS queries from untrusted clients
2. **Upstream Boundary**: Responses from upstream DNS servers
3. **Management Boundary**: Administrative API and Web UI
4. **Configuration Boundary**: YAML configuration files
5. **Update Boundary**: Filter list downloads and software updates

---

## 2. Threat Categories

### STRIDE Analysis

| Threat | Category | Description |
|--------|----------|-------------|
| DNS Spoofing | Tampering | Malicious DNS responses poisoning cache |
| DNS Amplification | DoS | Using SANAD-DNS for amplification attacks |
| Cache Poisoning | Tampering | Injecting malicious DNS records into cache |
| Query Flooding | DoS | Overwhelming DNS server with queries |
| DoQ Resource Exhaustion | DoS | Exhausting QUIC connection resources |
| Filter List Tampering | Tampering | Malicious filter lists injecting rules |
| API Unauthorized Access | Elevation | Gaining admin access without authorization |
| Configuration Injection | Tampering | Malicious YAML configuration |
| DNS Tunneling | Information | Using DNS for data exfiltration |
| Rebinding Attacks | Elevation | DNS responses pointing to internal IPs |

---

## 3. Attack Vectors and Mitigations

### 3.1 Network-Based Attacks

#### DNS Spoofing / Cache Poisoning

**Attack**: Attacker sends forged DNS responses to poison cache.

**Mitigations**:
- DNS response validation (matching query ID, source port)
- DNSSEC validation (independent of transport encryption)
- Response source verification (expected upstream)
- Cache key includes DNSSEC flags and upstream context

**Residual Risk**: Low (with DNSSEC), Medium (without DNSSEC)

---

#### DNS Amplification

**Attack**: Attacker sends small queries with spoofed source IP, causing SANAD-DNS to send large responses to victim.

**Mitigations**:
- Response size limits (prevent large DNS responses)
- Rate limiting per source IP
- EDNS buffer size restrictions
- Query rate limiting (per client, per domain)

**Residual Risk**: Low (with rate limiting enabled)

---

#### Query Flooding / DoS

**Attack**: Overwhelming DNS server with excessive queries.

**Mitigations**:
- Global rate limiting (queries per second)
- Per-client rate limiting
- Connection limits (TCP, DoQ)
- Bounded query queue
- Resource limits (memory, CPU)

**Residual Risk**: Low (with proper limits configured)

---

#### DoQ Resource Exhaustion

**Attack**: Opening many QUIC connections to exhaust server resources.

**Mitigations**:
- Maximum concurrent QUIC connections
- Stream limits per connection
- Handshake timeout limits
- Buffer size restrictions
- Connection rate limiting

**Residual Risk**: Low (with connection limits)

---

### 3.2 Upstream-Based Attacks

#### Malicious Upstream Responses

**Attack**: Compromised upstream DNS server returns malicious records.

**Mitigations**:
- DNSSEC validation (when enabled)
- Multiple upstream servers with failover
- Response validation (unexpected record types)
- Cache key includes upstream context
- Upstream health monitoring

**Residual Risk**: Medium (depends on upstream trust)

---

#### DNSSEC Validation Bypass

**Attack**: Attacker attempts to bypass DNSSEC validation.

**Mitigations**:
- Full chain-of-trust validation
- Signature verification
- Expiration checking
- Unsupported algorithm rejection
- Clear failure behavior (fail-open vs fail-closed)

**Residual Risk**: Low (with proper DNSSEC implementation)

---

### 3.3 Management Plane Attacks

#### API Unauthorized Access

**Attack**: Attacker gains admin access to management API.

**Mitigations**:
- Strong authentication (Argon2id password hashing)
- Session management (secure cookies, tokens)
- CSRF protection
- Admin interface binding (localhost only by default)
- Rate limiting on API endpoints
- Audit logging of admin actions

**Residual Risk**: Low (with proper authentication)

---

#### Configuration Injection

**Attack**: Malicious YAML configuration file modifies system behavior.

**Mitigations**:
- Configuration validation before applying
- Schema validation (strict parsing)
- Sandbox configuration loading
- Configuration file permissions (read-only for service)
- Version control for configuration changes

**Residual Risk**: Low (with validation and permissions)

---

### 3.4 Filter and Update Attacks

#### Malicious Filter Lists

**Attack**: Compromised filter list injects malicious rules.

**Mitigations**:
- Filter list signature verification (when available)
- Size and time limits on downloads
- Rule complexity limits
- Filter compilation sandboxing
- Rollback capability for bad updates

**Residual Risk**: Low (with verification and limits)

---

#### Supply Chain Attacks

**Attack**: Compromised dependencies or build process.

**Mitigations**:
- SBOM (Software Bill of Materials)
- Dependency auditing (cargo-audit, cargo-deny)
- Signed releases
- Reproducible builds
- Vulnerability scanning (Trivy, OSV-Scanner)

**Residual Risk**: Low (with proper auditing)

---

### 3.5 Privacy Attacks

#### DNS Query Logging Exposure

**Attack**: Unauthorized access to query logs reveals user activity.

**Mitigations**:
- Query log encryption at rest
- Access control on log files
- Configurable retention policies
- Option to disable logging entirely
- No passwords or TLS keys in logs

**Residual Risk**: Low (with proper access control)

---

#### DNS Rebinding

**Attack**: DNS response points to internal IP, bypassing network security.

**Mitigations**:
- Policy-based filtering of private IP ranges
- Configurable rebinding protection
- Exception lists for legitimate internal services
- Response validation before caching

**Residual Risk**: Low (with rebinding protection enabled)

---

## 4. Security Controls Summary

| Control | Implementation | Status |
|---------|---------------|--------|
| Transport Encryption | TLS 1.3 via Rustls | ✅ Planned |
| DNSSEC Validation | Hickory DNS validation | ✅ Planned |
| Rate Limiting | Per-client, per-domain | ✅ Planned |
| Connection Limits | Max connections, streams | ✅ Planned |
| Response Validation | Query ID, source port | ✅ Planned |
| Filter Verification | Signature checking | ✅ Planned |
| API Authentication | Argon2id, sessions | ✅ Planned |
| CSRF Protection | Token-based | ✅ Planned |
| Configuration Validation | Schema validation | ✅ Planned |
| Audit Logging | Admin actions | ✅ Planned |
| Dependency Auditing | cargo-audit, SBOM | ✅ Planned |
| Rebinding Protection | Private IP filtering | ✅ Planned |

---

## 5. Security Testing Plan

### 5.1 Penetration Testing

- DNS spoofing attempts
- Cache poisoning attempts
- DoS attacks (query flooding, DoQ exhaustion)
- API authentication bypass attempts
- Configuration injection attempts

### 5.2 Fuzzing

- DNS packet fuzzing (malformed queries)
- Filter rule fuzzing (invalid syntax)
- Configuration fuzzing (invalid YAML)
- API endpoint fuzzing (unexpected inputs)

### 5.3 Vulnerability Scanning

- Dependency scanning (cargo-audit)
- Container scanning (Trivy)
- Code scanning (CodeQL, Semgrep)
- License compliance checking

---

## 6. Incident Response

### Detection

- Monitor for unusual query patterns
- Alert on high error rates
- Detect cache poisoning attempts
- Monitor resource usage (memory, CPU)

### Response

1. **Immediate**: Rate limit or block offending source
2. **Short-term**: Review logs, identify attack vector
3. **Long-term**: Apply security patches, update filters

### Recovery

- Rollback malicious filter updates
- Restore from known-good configuration
- Restart with clean cache
- Update DNSSEC keys if compromised

---

## 7. Security Roadmap

| Phase | Security Focus |
|-------|---------------|
| P3 | Configuration validation, API authentication |
| P4 | Filter rule complexity limits |
| P5 | DNS response validation, cache poisoning protection |
| P6 | DNSSEC validation, TLS 1.3, DoQ security |
| P7 | API security, CSRF protection, audit logging |
| P8 | Rebinding protection, threat intelligence |
| P9 | Security audit, penetration testing, hardening |

---

## 8. Compliance and Standards

- **RFC 8767**: Serve-Stale for DNS cache resilience
- **RFC 8932**: DNS privacy recommendations
- **RFC 4033-4035**: DNSSEC validation
- **RFC 7858**: DNS over TLS (DoT)
- **RFC 8484**: DNS over HTTPS (DoH)
- **RFC 9000**: QUIC protocol (DoQ)

---

**Document Version**: 1.0
**Last Updated**: 2026-12-08
**Next Review**: After P6 (Encrypted DNS & Security)
