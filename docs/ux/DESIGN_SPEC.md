# SANAD-DNS — UX Architecture & Design Specification

**Product:** SANAD-DNS — Sovereign High-Performance DNS Platform  
**Visual identity:** ADAPTIVE NEO-INDUSTRIAL  
**Status:** Phase 1 — Design specification (governs Phase 2+ implementation)  
**Locales:** Arabic (RTL, first-class) + English (LTR)

---

## 0. Context & baseline

- Rust core: workspace under `sanad-dns/` (crates: `dns-engine`, `dns-cache`, `dns-resolver`, `filter-index`, `policy-engine`, `query-logger`, `config-engine`, `management-api`, `diagnostic-engine`, `sanad-mcp`, `sanad-android`).
- Backend surface for clients: `sanad-mcp` (JSON-RPC 2.0 over STDIO, zero network exposure) and a future Axum REST/WebSocket management API (localhost by default).
- `cargo check --workspace` passes cleanly; `sanad-mcp` and core crate tests pass.
- No Android SDK/Java in this environment → Android UI (Kotlin/Compose) is specified here but **not compilable now**; iOS/desktop are out of scope.
- Node.js v22 + npm available → Web prototype is buildable here.

> Governing principle: **Make complex network technology feel simple without hiding its power.** Beginner understands status; administrator reaches technical details; security specialist gets evidence, precise controls, and actionable diagnostics — in ONE connected application, not three.

---

## 1. Five UX principles (applied to SANAD-DNS)

| Principle | What it means for SANAD-DNS |
|---|---|
| **Instant Clarity** | First screen answers: Is the DNS engine working? Is the network protected? Are filters active? Is something wrong? What is the next action? No raw-log interpretation before system health. |
| **Progressive Intelligence** | 3 levels: Level 1 essential (status, key metrics, alerts, primary actions), Level 2 advanced (trends, cache, filtering, network), Level 3 expert (diagnostics, raw events, advanced config). Natural drill-down between levels. |
| **Zero Unnecessary Friction** | Block/allow a domain, inspect a request, diagnose a bottleneck, update a filter list — each in the fewest taps/clicks. No dead buttons, no decorative controls pretending to work. |
| **Explainable Intelligence** | Every diagnostic answers: what/when/which component/how serious/evidence/remediation/risk-if-ignored. Measured facts (OBSERVED) separated from hypotheses (INFERRED) from actions (RECOMMENDED). |
| **Visual Restraint** | Beautiful through composition, spacing, typography, hierarchy, transitions, clarity — not glow/motion/glass overload. Dark-first premium cybersecurity aesthetic. |

---

## 2. Visual identity: Adaptive Neo-Industrial

### 2.1 Design tokens (single source of truth; consumed by Web CSS and, later, Android resources)

**Color (semantic)**
- Background primary: `#090E19`
- Background secondary: `#0D1422`
- Surface primary: `#121C2B`
- Surface elevated: `#192638`
- Border subtle: `#233247`
- Primary blue: `#3987FF`
- Electric cyan: `#25D9D0`
- Subtle violet: `#8775FF`
- Success: `#22C58B`
- Warning: `#F5B942`
- Danger: `#F05252`
- Text primary: `#EDF3FC`
- Text secondary: `#9AAAC0`
- Text muted: `#64758D`

**Typography**
- Headings: Inter / IBM Plex Sans
- Body: IBM Plex Sans Arabic (Arabic) / Inter (Latin) — Arabic is NOT a fallback afterthought; same design attention.
- Monospace (technical values, domains, IPs): JetBrains Mono

**Geometry**
- Spacing system: 4dp/4px base increments.
- Densities: compact / comfortable.
- Touch targets: ≥ 48×48 dp (Android), ≥ 44×44 px (Web).
- Border radius: refined, not cartoon-rounded (e.g., 8–12 dp for cards).
- Elevation: subtle, purposeful.

**Motion**
- Micro-interactions: 120–180 ms; standard transitions: 180–250 ms; larger: 250–350 ms only when justified.
- Consistent easing; respect `prefers-reduced-motion`; no perpetual spin/pulse/bounce.

---

## 3. Information architecture (organized by user task, not crate name)

Primary sections:

1. **Overview** — Dashboard: system health, KPIs, attention, quick actions.
2. **DNS Activity** — Query log: search, filters (domain/client/status/time), allow/block, detail view with blocking explanation.
3. **Filtering** — Filter lists, allow/block rules, custom rules, conflicts, rollback, test domain.
4. **Cache** — Hit/miss ratio, utilization, evictions, memory, efficiency trend.
5. **Network** — Interfaces, upstream DNS status, latency, connection health, failure trends.
6. **Monitoring** — Alerts, health trends, resource usage.
7. **Diagnostics** — Active issues, severity, evidence, root-cause hypotheses, remediation (inspect → preview → confirm → execute → verify → rollback).
8. **Security** — Audit log, sessions/tokens, permissions, remote-access status.
9. **Reports** — Exportable diagnostic/reporting.
10. **Settings** — General, privacy/logging, updates, mode (Standard/Expert).

**Global Command Center:** instant search/dispatch — navigate, find domains/settings/diagnostics/alerts, execute safe common actions, discover keyboard shortcuts (Web).

---

## 4. Dashboard (the one exceptional screen to build first)

**Top identity:** SANAD-DNS mark, engine status, network connectivity, protection status, last update, operating mode (meaningful status labels, not bare colors).

**System health overview:** DNS Engine / Filtering / Cache / Network / Security / Monitoring — each: state, relevant metric, last state change, link to detail.

**KPI visualization (every KPI: value, unit, time window, trend, explanation):**
- DNS queries/sec, total processed, avg latency, P95 latency, cache hit ratio, blocked requests, CPU, memory.

**Performance visualization (few, meaningful charts; time-range control; hover/tap detail):**
- DNS throughput, response latency, cache hit/miss, resource usage, blocking trends, upstream availability.

**Intelligence & attention:** severity-sorted changes (Normal / Informational / Attention required / Critical) with explanation + next action.

**Primary quick actions:** Block domain, Allow domain, Flush cache, Run diagnostics, Update filter list.

**Responsive:** sidebar (desktop) / bottom navigation (Android phone) / rail (tablet). Arabic RTL + English LTR.

---

## 5. Component families (shared tokens, native implementations per platform)

Navigation: `AppSidebar`, `NavigationRail`, `BottomNavigation`, `TopBar`, `Breadcrumbs`, `CommandPalette`.
Data: `MetricCard`, `MetricTrend`, `StatusIndicator`, `HealthOverview`, `DataTable`, `LiveChart`, `Timeline`, `EventRow`.
Diagnostics: `DiagnosticSummary`, `SeverityBadge`, `EvidencePanel`, `RootCausePanel`, `RecommendationCard`, `RemediationPreview`.
Actions: `PrimaryButton`, `SecondaryButton`, `IconButton`, `SplitButton`, `ActionMenu`, `ConfirmationDialog`.
Feedback: `Toast`, `InlineAlert`, `EmptyState`, `Skeleton`, `ProgressIndicator`, `ErrorRecovery`.
Surfaces: `StandardSurface`, `ElevatedSurface`, `GlassSurface`, `ModalSurface`, `DetailPanel`.

Every component: variants, states, accessible behavior, responsive behavior, design-token integration, usage examples.

---

## 6. Backend contract the Dashboard consumes

Short term (available now): `sanad-mcp` JSON-RPC 2.0 over STDIO methods:
- `sanad.getStats`, `sanad.getCacheStats`, `sanad.getFilterStats`, `sanad.getQueryLog`
- `sanad.getSystemStatus`, `sanad.listFindings`, `sanad.getInvestigationContext`, `sanad.getHotspots`, `sanad.runDiagnostics`
- `sanad.blockDomain`, `sanad.allowDomain`, `sanad.flushCache`
- `sanad.generateToken`, `sanad.revokeToken`, `sanad.listTokens`

Long term: Axum REST + WebSocket management API (localhost binding, auth, TLS for remote, CSP, CORS, rate limiting) — Web hosting optional and independent of the DNS engine.

---

## 7. Privacy & trust (visible in UX)

Query-recording settings, log retention, remote-access status, data-sharing controls, permission explanations, sensitive-data masking, audit history, safe export. No secrets in frontend/assets/URLs/logs/diagnostic reports. No silent exposure of DNS history to a remote browser.

---

## 8. Acceptance criteria (Dashboard gate before expanding)

- Looks like a premium cybersecurity product; distinctive visual identity; coherent typography; consistent hierarchy; no generic templates; excellent on Android + Web.
- Main system health immediately understandable; common tasks discoverable; complex info progressively revealed; consistent navigation; errors understandable; important actions have clear feedback.
- Diagnostics evidence-based; recommendations contextual; facts vs hypotheses separated; actions safe; user in control.
- Smooth scrolling, fast interactions, efficient updates, bounded event processing.
- Arabic + English; RTL + LTR; keyboard nav; screen-reader labels; contrast; font scaling; reduced motion; touch targets.
- No fake metrics, no dead buttons, no broken navigation, no unverified diagnostic claims.

---

## 9. Phases (implementation strategy)

- **Phase 0** Repository reconnaissance — DONE.
- **Phase 1** UX architecture + design specification — this document (DONE).
- **Phase 2** Design system + representative Dashboard (Web prototype) — next.
- **Phase 3** Visual reviews & refinement until quality criteria met.
- **Phase 4** Rust Web Server + API contracts (Axum).
- **Phase 5** Complete Web experience.
- **Phase 6** Native Android experience (when Android SDK available).
- **Phase 7** Diagnostics, monitoring, intelligent recommendations.
- **Phase 8** Performance, security audit, accessibility validation.
- **Phase 9** Final visual + functional acceptance.
