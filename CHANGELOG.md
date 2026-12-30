# Changelog

## [1.1.0] - 2026-12-30

### Added
- Pure Blood `0.0.26` Large-Scale Network Orchestration & 5-Boundary Multi-Tenant Isolation Engine (`src/kube_orchestrator_isolation.blood` + `src/kube_orchestrator_isolation_tests.blood`):
  - **Multi-Region Cluster Scheduler (`1,000-10,000+` Nodes):** Per-node `cpu_millicores`, `mem_mib`, `gpu_vram_mib`, `geo_region`, `zone_id`, `pqc_rtt_ms`, `taints`, and `healthy` accounting; deterministic best-fit bin-packing with anti-affinity zone spread; strict priority preemption (`P0Critical` evicts `P2Batch` cleanly, NEVER preempts equal/higher priority -> `PreemptionDenied`); atomic failure rollback; deterministic `BLAKE3` `SchedulePlanReceipt`.
  - **Bounded HPA Autoscaler & Progressive Canary SLO Rollback:** Integer-arithmetic HPA (`min_replicas <= desired <= max_replicas`) with deadband tolerance and cooldown anti-flapping stabilization (`HoldWithinTolerance`, `HoldCooldown`); staged `10% -> 25% -> 50% -> 100%` canary promotion gated by `max_error_bps`, `max_p99_ms`, and `min_sample_requests` with automatic fail-closed rollback to the verified `stable_plan_cid` on SLO breach.
  - **5-Boundary Multi-Tenant Isolation Engine (`IsolationProfile`):**
    1. `WasmSandbox` (hard fuel, linear memory, wall-clock caps + zero host FS -> `SandboxLimitExceeded`, `HostFsDenied`)
    2. `LinuxNamespaceCgroup` (mandatory PID/NET/MNT/IPC/UTS + non-privileged + cgroup caps -> `PrivilegedContainerDenied`, `MissingNamespaceIsolation`, `CgroupLimitInvalid`)
    3. `ZeroTrustNetworkPolicy` (default-deny East-West requiring mutual attenuated `ed25519-attenuated-v1` grants on BOTH tenants -> `CrossTenantTrafficDenied`)
    4. `SecretEgressFence` (10-family secret/PII scanner on env vars, egress hosts, and payloads -> `SecretRejected`)
    5. `HardwarePasskeyFence` (`Pay`, `SignLegal`, `PermanentDelete`, `ExternalSend` strictly blocked from isolated workloads -> `PasskeyRequired` -> `ce://approve`)
- `37/37` Pure Blood `0.0.26` VM tests passing (`18` core + `19` orchestration/HPA/canary-rollback/5-boundary-isolation/1,024-node & 4,096-node stress tests), `0` lint findings.
- Upgraded live `ce://groups` web UI in-place (`Orbitron`/`Oxanium`/`JetBrains Mono`, zero box overflow) with interactive Cluster Scheduler & 16-Zone Spread / HPA Gauge, Progressive Canary Rollout & Auto SLO Rollback simulator, and 5-Boundary Multi-Tenant Isolation & East-West `CrossTenantTrafficDenied` proof matrix while preserving 100% of existing topology graph & 5 flagship bundles.

### Rollback Target
- Previous verified release: `v1.0.1` (`41c7267`).
- Exact rollback command: `git checkout v1.0.1`

## [1.0.1] - 2026-12-30

### Changed
- Aligned repository, cell DNA, capability manifest, and CLI metadata cleanly to the enterprise-friendly `MIT` License while keeping 100% Pure Blood `0.0.26` core/engine/cell logic (zero Python/Node core logic).

## [1.0.0] - 2026-12-30

### Added
- Pure Blood `0.0.26` core (`cell:ce.groups@1.0.0`, `CE-GROUPS-AGGREGATOR-1.0`) with:
  - Declarative `CapabilityGroup` graph supporting permissionless `ce://<slug>@<pub16>` + optional dual-rail `https://` members across arbitrary hosts and organizations
  - Recursive Group-of-Groups nesting with fail-closed DFS cycle detection (`GroupCycleDetected`)
  - Typed `GroupConfig` overrides with 10-family secret scrubbing (`SecretRejected`), loopback blocking (`LoopbackForbidden`), and budget cap checks (`BudgetExceeded`)
  - Least-privilege `ed25519-attenuated-v1` inter-capability edge grant synthesis (`UndeclaredEdge`, `EscalationDenied`, `ScopeLeakBlocked`)
  - Deterministic `BLAKE3` `group_cid` / `deployment_plan_cid`, multi-host health evaluation with fallback mirror activation, atomic group revision rollback (`RollbackReceipt`), and exact integer multi-vendor revenue splits
  - Hardware passkey enforcement for `Pay`, `SignLegal`, `PermanentDelete`, and `ExternalSend` via `ce://approve`
- `18/18` Pure Blood VM tests passing with `0` lint findings
- Zero-dependency type-safe Rust `ce-group-apply` CLI (`cli/`) with spec-compliant BLAKE3 parity, live `/.well-known/ce-capability.json` verification, and clean-`$HOME` validation
- 5 flagship install-at-once `GROUPS` published to live `ce://market` (`PublicOpenSource`)
- Interactive `ce://groups` Multi-Host Capability Topology & Group Composer web UI (`TRANA-CAP-CONTENT-1.0`, `ce://brand` Archival Letterpress × Twinton Observatory aesthetic)
