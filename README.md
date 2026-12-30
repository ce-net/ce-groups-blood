# `ce-groups-blood` (`cell:ce.groups@1.0.0`, `v1.1.0`, `ce://groups`)

**CE-Net `GROUPS` & Distributed Capability Aggregator ("Kubernetes on Steroids")** — Pure Blood `0.0.26` core with large-scale multi-region network orchestration (`1,000-10,000+` nodes), bounded HPA autoscaling, progressive canary SLO auto-rollback, 5-boundary multi-tenant isolation, 1-command `ce-group-apply` installer CLI, and live `ce://groups` interactive multi-host topology & orchestration UI wired directly into `ce://market` and `ce://approve`.

## Why `GROUPS`

On CE-Net, **one App is actually dozens or hundreds of independent capabilities hosted anywhere on earth** (clouds, home servers, Tailscale, Cloudflare, edge workers) all working together cleanly:

- **Declarative `CapabilityGroup` Graph:** Composes `1..1024` capabilities (`ce://<slug>` or permissionless external `ce://<slug>@<pub16>` + optional dual-rail `https://`) with **recursive Group-of-Groups nesting** and fail-closed DFS cycle detection (`GroupCycleDetected`).
- **Large-Scale Multi-Region Cluster Scheduler (`1,000-10,000+` Nodes):** Tracks per-node `cpu_millicores`, `mem_mib`, `gpu_vram_mib`, `geo_region`, `zone_id`, `pqc_rtt_ms`, `taints`, and `healthy` state with deterministic best-fit bin-packing, anti-affinity zone spread, strict priority preemption (`P0Critical` evicts `P2Batch` cleanly and NEVER preempts equal/higher priority -> `PreemptionDenied`), atomic failure rollback, and deterministic `BLAKE3` `SchedulePlanReceipt`.
- **Bounded HPA Autoscaler & Progressive Canary SLO Rollback:** Computes bounded replica decisions (`min_replicas <= desired <= max_replicas`) with deadband tolerance and cooldown stabilization to prevent flapping, plus staged `10% -> 25% -> 50% -> 100%` canary rollouts with automatic fail-closed rollback to the verified `stable_plan_cid` whenever error rate (`max_error_bps`), p99 latency (`max_p99_ms`), or pod health breaches SLO.
- **5-Boundary Multi-Tenant Isolation & Blast-Radius Containment (`IsolationProfile`):**
  1. **`WasmSandbox`:** Hard fuel, linear-memory, and wall-clock caps + zero host filesystem (`SandboxLimitExceeded`, `HostFsDenied`).
  2. **`LinuxNamespaceCgroup`:** Mandatory PID/NET/MNT/IPC/UTS namespace isolation + CPU/memory cgroup limits (`PrivilegedContainerDenied`, `MissingNamespaceIsolation`).
  3. **`ZeroTrustNetworkPolicy`:** Default-deny East-West traffic; cross-tenant packets succeed ONLY when BOTH tenants hold matching attenuated `ed25519-attenuated-v1` grants (`CrossTenantTrafficDenied`).
  4. **`SecretEgressFence`:** 10-family secret/PII scanner blocking raw keys/tokens in env vars, egress hosts, and payloads (`SecretRejected`).
  5. **`HardwarePasskeyFence`:** `Pay`, `SignLegal`, `PermanentDelete`, and `ExternalSend` strictly blocked from isolated workloads (`PasskeyRequired` -> `ce://approve`).
- **Typed `GroupConfig` Overrides & Least-Privilege Inter-Capability Wiring:** Synthesizes `ed25519-attenuated-v1` capability grants strictly along declared `caller -> target` edges (`UndeclaredEdge`, `EscalationDenied`, `ScopeLeakBlocked`) with 10-family secret scrubbing (`SecretRejected`) and loopback/traversal blocking (`LoopbackForbidden`).
- **Multi-Host Health, Atomic Rollback & Hardware Passkey Locks:** Computes deterministic `BLAKE3` `group_cid` and `deployment_plan_cid`, tracks versioned revisions for atomic rollback (`RollbackReceipt`), settles paid multi-vendor revenue splits (`10000` bps exact integer math) through `ce://market`, and hard-enforces all 4 hardware passkey locks (`ce://approve`).

## Flagship Install-At-Once `GROUPS` on `ce://market`

1. `group-new-internet-os` — Full Agentic-Native Internet Starter Network
2. `group-global-supercomputer` — Planetary Sandboxed Compute Network
3. `group-open-wechat-miniapp` — Drop-In Mini-App Platform
4. `group-hardware-factory-mesh` — Autonomous Hardware, BOM & Factory Supply Chain
5. `group-zero-central-community-host` — Sovereign Community Node & Market Mirror

## Quick Start

```bash
# Pure Blood 0.0.26 verification (run on an admitted Linux worker)
blood check && blood lint && blood test --engine vm && blood run -- self-check

# 1-command group plan & verification
ce-group-apply --manifest examples/group-new-internet-os.json --dry-run --verify

# 1-command install from ce://market
ce-market-cli install-bundle group-new-internet-os --version 1.0.0
```

## License

Licensed under the enterprise-friendly `MIT` License.
