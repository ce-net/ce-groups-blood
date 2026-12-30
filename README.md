# `ce-groups-blood` (`cell:ce.groups@1.0.0`, `ce://groups`)

**CE-Net `GROUPS` & Distributed Capability Aggregator ("Kubernetes on Steroids")** — Pure Blood `0.0.26` core, 1-command `ce-group-apply` installer CLI, and live `ce://groups` interactive multi-host topology & composer wired directly into `ce://market` and `ce://approve`.

## Why `GROUPS`

On CE-Net, **one App is actually dozens or hundreds of independent capabilities hosted anywhere on earth** (clouds, home servers, Tailscale, Cloudflare, edge workers) all working together cleanly:

- **Declarative `CapabilityGroup` Graph:** Composes `1..1024` capabilities (`ce://<slug>` or permissionless external `ce://<slug>@<pub16>` + optional dual-rail `https://`) with **recursive Group-of-Groups nesting** and fail-closed DFS cycle detection (`GroupCycleDetected`).
- **Typed `GroupConfig` Overrides:** Declarative per-member or wildcard (`*`) overrides for region, replica count (`1..1000`), budget caps, visibility tiers (`PublicOpenSource`, `FederatedShared`, `OrgInternal`, `OwnerPrivate`), and fallback mirrors — guarded by a 10-family secret scrubber (`SecretRejected`) and loopback/traversal blocker (`LoopbackForbidden`).
- **Least-Privilege Attenuated Inter-Capability Wiring:** Synthesizes `ed25519-attenuated-v1` capability grants strictly along declared `caller -> target` edges. Undeclared targets fail closed with `UndeclaredEdge`; privilege widening fails closed with `EscalationDenied`; cross-scope public-to-private calls fail closed with `ScopeLeakBlocked` — zero cluster-admin blast radius.
- **Multi-Host Health, Atomic Rollback & Hardware Passkey Locks:** Computes deterministic `BLAKE3` `group_cid` and `deployment_plan_cid`, tracks versioned revisions for atomic rollback (`RollbackReceipt`), settles paid multi-vendor revenue splits (`10000` bps exact integer math) through `ce://market`, and hard-enforces all 4 hardware passkey locks (`Pay`, `SignLegal`, `PermanentDelete`, `ExternalSend` -> `ce://approve`).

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
