# SANAD-DNS Migration Guide

## Overview

This guide helps you migrate from AdGuard Home to SANAD-DNS while preserving your configuration, filters, and client settings.

---

## Prerequisites

- AdGuard Home v1.0.1 or later installed and configured
- SANAD-DNS installed (see Installation section)
- Backup of your AdGuard Home configuration (`AdGuardHome.yaml`)

---

## Migration Methods

### Method 1: Automatic Migration (Recommended)

Use the `sanad-migrate` utility to automatically convert your AdGuard Home configuration.

#### Step 1: Locate AdGuard Home Configuration

The default location is:
```bash
# Linux
/etc/adguardhome/AdGuardHome.yaml

# Docker
/opt/adguardhome/work/AdGuardHome.yaml

# Custom installation
<your-install-directory>/AdGuardHome.yaml
```

#### Step 2: Run Migration Utility

```bash
# Basic migration (auto-detect output)
sanad-migrate --input /path/to/AdGuardHome.yaml

# Specify output file
sanad-migrate --input /path/to/AdGuardHome.yaml --output /path/to/SANAD-DNS.yaml

# Validate compatibility only (no conversion)
sanad-migrate --input /path/to/AdGuardHome.yaml --validate-only
```

#### Step 3: Review Generated Configuration

The migration utility will:
1. Parse AdGuardHome.yaml
2. Convert to SANAD-DNS format
3. Validate the converted configuration
4. Generate a migration report

#### Step 4: Apply Configuration

```bash
# Copy generated config to SANAD-DNS location
cp SANAD-DNS.yaml /etc/sanad-dns/config.yaml

# Restart SANAD-DNS
systemctl restart sanad-dns
```

---

### Method 2: Manual Migration

If automatic migration fails or you prefer manual control, follow these steps.

#### Step 1: Backup Current Configuration

```bash
# Backup AdGuard Home config
cp /etc/adguardhome/AdGuardHome.yaml /etc/adguardhome/AdGuardHome.yaml.backup

# Backup filter lists
cp -r /etc/adguardhome/data/filters /etc/adguardhome/data/filters.backup
```

#### Step 2: Map Configuration Sections

| AdGuard Home Section | SANAD-DNS Equivalent | Notes |
|---------------------|---------------------|-------|
| `dns:` | `dns:` | DNS server settings |
| `filtering:` | `filtering:` | Filter configuration |
| `querylog:` | `query_log:` | Query logging settings |
| `statistics:` | `statistics:` | Statistics settings |
| `clients:` | `clients:` | Client profiles |
| `blocked_services:` | `blocked_services:` | Service blocking |
| `safe_search:` | `safe_search:` | Safe search settings |
| `parental_control:` | `parental_control:` | Parental control |
| `dhcp:` | `dhcp:` | DHCP settings (if supported) |

#### Step 3: Convert DNS Settings

**AdGuard Home:**
```yaml
dns:
  bind_host: 0.0.0.0
  port: 53
  upstream_dns:
    - 8.8.8.8
    - 8.8.4.4
  upstream_mode: parallel
  cache_size: 4194304
  enable_dnssec: false
```

**SANAD-DNS:**
```yaml
dns:
  listen_address: "0.0.0.0:53"
  upstream_servers:
    - address: "8.8.8.8"
      protocol: "udp"
      weight: 1
    - address: "8.8.4.4"
      protocol: "udp"
      weight: 1
  upstream_selection: "parallel"
  cache:
    enabled: true
    size_mb: 4
    ttl_override: 0
  dnssec:
    enabled: false
    validation_mode: "none"
```

#### Step 4: Convert Filter Settings

**AdGuard Home:**
```yaml
filtering:
  protection_enabled: true
  filtering_enabled: true
  parental_enabled: false
  safe_search_enabled: false
  blocked_response_ttl: 10
  rules:
    - "||example.com^"
    - "@@||whitelist.com^"
```

**SANAD-DNS:**
```yaml
filtering:
  enabled: true
  protection: true
  parental_control:
    enabled: false
  safe_search:
    enabled: false
  blocked_response_ttl: 10
  custom_rules:
    - type: "domain"
      pattern: "example.com"
      action: "block"
    - type: "domain"
      pattern: "whitelist.com"
      action: "allow"
```

#### Step 5: Convert Client Settings

**AdGuard Home:**
```yaml
clients:
  - name: "Living Room TV"
    ids:
      - "192.168.1.100"
      - "00:11:22:33:44:55"
    use_global_settings: false
    filtering_enabled: true
    parental_enabled: true
    safe_search_enabled: true
```

**SANAD-DNS:**
```yaml
clients:
  - name: "Living Room TV"
    identifiers:
      - type: "ip"
        value: "192.168.1.100"
      - type: "mac"
        value: "00:11:22:33:44:55"
    policy:
      use_global: false
      filtering: true
      parental_control: true
      safe_search: true
```

#### Step 6: Import Filter Lists

```bash
# Copy filter lists to SANAD-DNS data directory
cp -r /etc/adguardhome/data/filters/* /var/lib/sanad-dns/filters/

# Update filter list configuration in SANAD-DNS.yaml
filtering:
  filter_lists:
    - name: "AdGuard Base"
      url: "https://adguardteam.github.io/AdGuardSDNSFilter/Filters/filter.txt"
      enabled: true
    - name: "Custom List"
      path: "/var/lib/sanad-dns/filters/custom.txt"
      enabled: true
```

---

## Post-Migration Verification

### Step 1: Verify DNS Resolution

```bash
# Test DNS resolution
nslookup google.com localhost
dig @localhost google.com

# Test with specific client
nslookup google.com localhost -client=192.168.1.100
```

### Step 2: Verify Filtering

```bash
# Test blocked domain
nslookup doubleclick.net localhost
# Should return blocked response (0.0.0.0 or NXDOMAIN)

# Test allowed domain
nslookup google.com localhost
# Should return valid IP address
```

### Step 3: Verify Client Policies

```bash
# Test client-specific filtering
nslookup youtube.com localhost -client=192.168.1.100
# Should apply parental control rules

# Test global filtering
nslookup youtube.com localhost
# Should apply global rules
```

### Step 4: Verify Query Logging

```bash
# Check query log
tail -f /var/log/sanad-dns/query.log

# Verify statistics
curl http://localhost:8080/api/statistics
```

---

## Rollback Plan

If migration fails, you can rollback to AdGuard Home:

### Step 1: Stop SANAD-DNS

```bash
systemctl stop sanad-dns
```

### Step 2: Restore AdGuard Home Configuration

```bash
cp /etc/adguardhome/AdGuardHome.yaml.backup /etc/adguardhome/AdGuardHome.yaml
```

### Step 3: Restart AdGuard Home

```bash
systemctl restart adguardhome
```

### Step 4: Verify AdGuard Home

```bash
# Test DNS resolution
nslookup google.com localhost

# Verify filtering
nslookup doubleclick.net localhost
```

---

## Common Migration Issues

### Issue 1: Configuration Validation Fails

**Symptoms**: Migration utility reports validation errors.

**Solution**:
1. Check AdGuard Home configuration syntax
2. Verify all required fields are present
3. Check for deprecated settings
4. Review migration report for specific errors

### Issue 2: Filter Lists Not Loading

**Symptoms**: Filter lists are not applied after migration.

**Solution**:
1. Verify filter list URLs are accessible
2. Check filter list file permissions
3. Review filter compilation logs
4. Manually download and import filter lists

### Issue 3: Client Policies Not Applied

**Symptoms**: Client-specific filtering is not working.

**Solution**:
1. Verify client identifiers (IP, MAC) are correct
2. Check client policy configuration
3. Review client assignment logs
4. Test with explicit client identification

### Issue 4: DNS Resolution Fails

**Symptoms**: DNS queries are not resolving.

**Solution**:
1. Verify upstream DNS servers are reachable
2. Check firewall rules (port 53)
3. Review DNS server logs
4. Test with alternative upstream servers

---

## Migration Checklist

- [ ] Backup AdGuard Home configuration
- [ ] Run migration utility
- [ ] Review generated configuration
- [ ] Apply configuration to SANAD-DNS
- [ ] Verify DNS resolution
- [ ] Verify filtering
- [ ] Verify client policies
- [ ] Verify query logging
- [ ] Test encrypted DNS (DoH, DoT, DoQ)
- [ ] Monitor for 24 hours
- [ ] Keep AdGuard Home backup for 30 days

---

## Support

If you encounter issues during migration:

1. Check the migration report for errors
2. Review SANAD-DNS logs (`/var/log/sanad-dns/`)
3. Consult the troubleshooting guide
4. Open an issue on GitHub with migration details

---

**Document Version**: 1.0
**Last Updated**: 2026-12-08
**Next Review**: After P3 (Configuration & API Compatibility)
