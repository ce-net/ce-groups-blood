# Changelog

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
