# 15 — Deployment and Scaling

| Field | Value |
|---|---|
| Document | 20-platform/15-deployment-scaling |
| Status | Draft |
| Date | 2026-12-09 |
| Applies to | Infrastructure, live edge, meets, storage |

## 1. Purpose

This document defines how the platform is deployed and scaled to 1M live viewers and 10k meetings. It covers topology, regions, node roles, host tuning, capacity, failover, and cost.

## 2. Topology

```
                    ┌──────────────────┐
                    │  control plane   │  multi-region, active-active
                    │  API / DB / Redis│
                    └────────┬─────────┘
                             │
        ┌────────────────────┼────────────────────┐
        ▼                    ▼                    ▼
  ┌───────────┐        ┌───────────┐        ┌───────────┐
  │ origin EU │        │ origin US │        │ origin AP │
  │ ingest    │        │ ingest    │        │ ingest    │
  │ transcode │        │ transcode │        │ transcode │
  │ archive   │        │ archive   │        │ archive   │
  │ core relay│        │ core relay│        │ core relay│
  └─────┬─────┘        └─────┬─────┘        └─────┬─────┘
        │                    │                    │
        └────────────────────┼────────────────────┘
                             │ core mesh
        ┌────────────────────┼────────────────────┐
        ▼                    ▼                    ▼
  ┌───────────┐        ┌───────────┐        ┌───────────┐
  │ edge EU   │        │ edge US   │        │ edge AP   │
  │ relay     │        │ relay     │        │ relay     │
  │ HLS export│        │ HLS export│        │ HLS export│
  └─────┬─────┘        └─────┬─────┘        └─────┬─────┘
        │                    │                    │
        ▼                    ▼                    ▼
     viewers              viewers              viewers
```

## 3. Node roles

| Role | Hardware | Runtime | Scale |
|---|---|---|---|
| Meets signaling | 4-8 cores | `focus` + Prosody/xmpp | 10k meetings |
| Meets bridge | 8-16 cores, 10-25 GbE | `bridge` | 100 endpoints per node |
| Live origin | 16-32 cores + GPU | ingest + transcode + archive + core relay | per broadcast |
| Live core relay | 8-16 cores, 10-25 GbE | `live-relay` | regional |
| Live edge | 8-16 cores, 10-25 GbE | `live-relay` + `live-hls` | 50k viewers per node |
| Live control | 4-8 cores | `live-control` | stateless |
| Chat gateway | 4-8 cores | `chat` | 100k connections |
| Recorder | 8-16 cores + GPU | `recorder` | per meeting/broadcast |

## 4. Bare metal vs Kubernetes

- **Bare metal or VMs for media**: CPU pinning, huge pages, io_uring, NIC queues, SR-IOV, and predictable latency. Kubernetes adds scheduling and network overhead.
- **Kubernetes for control/chat/API**: stateless, autoscaling, easy deploys.
- **Kubernetes for media** only with host networking, CPU pinning, huge pages, and a tuned CNI; still measure.
- **Edge**: bare metal or dedicated VMs at PoPs; anycast/GeoDNS.
- **GPU nodes**: dedicated; MIG or time-slicing for transcode; pin broadcasts.

## 5. Host tuning

- BIOS: performance profile, turbo, C-states, PCIe ACS.
- Kernel: 6.12+ for io_uring features; `io_uring` enabled.
- `isolcpus` for media cores; `nohz_full`; `rcu_nocbs`.
- IRQ affinity: one queue per core.
- `ulimit -n` 1M; `memlock` unlimited; huge pages.
- `vm.swappiness=1`; THP; `tcp_rmem`/`tcp_wmem` for control.
- NIC: RSS/RFS, 10/25/100 GbE, jumbo frames if the path supports.
- `SO_REUSEPORT`, `SO_BUSY_POLL`, `SO_INCOMING_CPU`.
- `seccomp` allow io_uring; `CAP_NET_ADMIN` only where needed.
- Containers: host network, `--cpuset-cpus`, `--hugepages`, `--ulimit`.

## 6. Capacity planning

### 6.1 Meets

- 100 endpoints per 8-16 core bridge.
- 100 meetings per signaling node.
- 250 subscribers per room.
- Reserve 30% headroom for failover.

### 6.2 Live

- Each broadcast: one ingest, one transcode GPU, one archive writer.
- Each edge: 50k viewers (target; verify).
- 1M viewers: 20 edges minimum, 40 with 2x headroom, across 3+ regions.
- Core: one core relay per region, 2 for redundancy.
- Origin: 2 per region for redundancy.

### 6.3 Storage

- Live archive: 1 hour at 4 Mbps = 1.8 GB; at 2 Mbps = 0.9 GB.
- 1,000 broadcasts/day at 1 hour = 1.8 TB/day at 4 Mbps.
- HLS VOD duplicates the rendition ladder; plan 2-3x.
- Retention policy drives cost.

## 7. Cost

- Egress dominates. At 1 Mbps and 1M viewers, 450 TB/hour.
- AV1 saves 30-50% vs H.264.
- Audio-only saves 90%+.
- Edge cache and dedup reduce upstream egress.
- Use CDN/ISP peering for last-mile.
- Transcode GPU cost is small compared to egress for large audiences.
- Archive storage is small compared to egress.

## 8. Failover

| Layer | Strategy |
|---|---|
| DNS/anycast | Route to healthy edge; TTL short; health checks. |
| Edge | Stateless; clients reconnect; HLS CDN serves. |
| Core | Active-active; edge fails over. |
| Origin | Primary/standby; publisher takeover. |
| Control | Active-active; stateless; DB primary/standby. |
| Chat | Sharded; reconnect; history in Redis/Postgres. |
| Storage | Replicated object store; retries. |
| Transcode | Reschedule broadcast; GPU pool. |

## 9. Rolling upgrades

- Control: blue/green; DB migrations backward compatible.
- Edge: drain connections; clients reconnect to other edges.
- Core: drain routes; `moq-relay` handoff.
- Origin: publisher takeover with a new epoch.
- Bridge: drain conferences; move to another bridge.
- Recorder: restart with a gap; meeting continues.

## 10. Security and isolation

- mTLS for cluster links.
- JWT for clients.
- Network policies: media ports only between known roles.
- DDoS protection at the edge/CDN.
- Rate limits at ingress, control, and chat.
- Secrets management; no tokens in logs.
- Audit control actions.

## 11. Deployment artifacts

- Container images: `jitsi-rust-meets`, `jitsi-rust-origin`, `jitsi-rust-edge`, `jitsi-rust-control`, `jitsi-rust-chat`, `jitsi-rust-recorder`.
- Helm charts for control; systemd units for media.
- Terraform/OpenTofu for infrastructure.
- Ansible for host tuning.
- Nix for reproducible builds (optional).

## 12. Acceptance gates

- A regional deployment serves 10k viewers with < 1 s p95 join.
- A 3-region deployment serves 100k viewers with failover.
- Edge kill causes < 2 s interruption.
- Core kill causes < 2 s interruption.
- Origin kill causes < 5 s interruption.
- Rolling upgrade causes no meeting drop.
- Cost report is within budget.

## 13. Open decisions

1. Bare metal vs Kubernetes for media.
2. Cloud provider and regions.
3. Self-hosted edge vs managed CDN/MoQ.
4. GPU vendor and model.
5. Number of regions at launch.
6. Retention policy and storage class.
