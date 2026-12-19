# jitsi-rust — Document Set

Research and architecture documents for the Rust port of the Jitsi server stack. All documents follow the writing guide (ASD-STE100 adaptation).

| Doc | Title | Answers |
|---|---|---|
| [00](00-writing-guide.md) | Writing Guide | How every document and record must read |
| [01](01-ecosystem-overview.md) | Ecosystem Overview | What exists upstream, sizes, licenses, what we port |
| [02](02-media-plane.md) | Media Plane Architecture | How one packet flows; what the Rust `bridge` crate must do |
| [03](03-control-plane.md) | Control Plane Architecture | jicofo + Prosody behavior; the Rust `focus` and `xmpp` crates |
| [04](04-protocol-reference.md) | Protocol Reference | Every wire element: IQs, Colibri2, Jingle, bridge channel, profiles |
| [05](05-client-integration-rn.md) | Client Integration (RN + Nitro) | What clients need from servers; the Nitro Modules design |
| [06](06-topology.md) | Topology and Conformance Matrix | P2P vs SFU vs hybrid; the full-parity feature matrix; test strategy |
| [07](07-rust-port-architecture.md) | Rust Port Architecture | Workspace layout, dependency decisions, roadmap M0-M9, risks |
| [08](08-file-analysis-system.md) | File Analysis System | The traverse-and-think system: manifests, records, pipeline |
| [09](09-rustdesk-transport-lessons.md) | RustDesk Transport Lessons | Production Rust video-pipeline patterns we adopt (and reject) |
| [10](10-performance-playbook.md) | Performance Playbook | The checklist every hot-path record must answer |
| [11](11-agent-knowledge-base.md) | Agent Knowledge Base | Record format, linking rules, and how reimplementation agents consume the corpus |
| [12](12-upstream-defect-ledger.md) | Upstream Defect Ledger | Verified upstream defects and the port stance for each |
| [13](13-port-review-and-execution-plan.md) | Port Review and Execution Plan | Current-state review, risks, revised roadmap, immediate backlog |
| [14](14-calls-meets-and-live.md) | Calls, Meets, and One-to-Many Live | Why live is a different product; architecture options; phased plan |

## Platform implementation set (docs/20-platform/)

The implementation blueprint for calls, meets, live, recording, and the RN client. Start at `20-platform/00-index.md`.

| Doc | Title |
|---|---|
| [00](20-platform/00-index.md) | Index, decisions, reading order |
| [01](20-platform/01-product-slo.md) | Product, scale, SLOs |
| [02](20-platform/02-system-architecture.md) | System architecture and data flow |
| [03](20-platform/03-protocols-codecs.md) | Protocol and codec decisions |
| [04](20-platform/04-meets-plane.md) | Meets media plane |
| [05](20-platform/05-live-studio.md) | Live studio and guests |
| [06](20-platform/06-live-ingest.md) | Live ingest |
| [07](20-platform/07-live-transcode.md) | Live transcode and ladder |
| [08](20-platform/08-live-distribution.md) | Live distribution and edge |
| [09](20-platform/09-live-control.md) | Live control plane |
| [10](20-platform/10-chat-reactions.md) | Chat and reactions |
| [11](20-platform/11-recording-replay.md) | Recording and replay |
| [12](20-platform/12-rust-workspace.md) | Rust workspace and modules |
| [13](20-platform/13-performance-architecture.md) | Performance architecture |
| [14](20-platform/14-observability-testing.md) | Observability and testing |
| [15](20-platform/15-deployment-scaling.md) | Deployment and scaling |
| [16](20-platform/16-security-auth.md) | Security and auth |
| [17](20-platform/17-roadmap-workstreams.md) | Roadmap and agent workstreams |
| [18](20-platform/18-adr-index-glossary.md) | ADR index and glossary |
| [19](20-platform/19-open-source-research.md) | Open-source library and project research |
| [20](20-platform/20-research-handoff.md) | Research handoff, locked decisions, spike plans |

## The analysis loop

The per-file analysis run lives outside `docs/`:

| File | Role |
|---|---|
| `analysis/ANCHOR.md` | Mission anchor. Agents re-read it every session. |
| `analysis/GOAL.md` | The loop procedure: batches, subagent prompts, review, state rules. |
| `analysis/worklist.json` | Source of truth: every in-scope file with priority, target, status. |
| `analysis/TODO.md` | Rendered checkbox view of the worklist. |
| `analysis/STATE.md` | Progress counters + batch log. |
| `analysis/records/` | One knowledge record per upstream file. |

## Reading order

1. New to the project: 01 → 06 → 07.
2. Implementing the bridge: 02 → 04 → 07.
3. Implementing the focus or XMPP server: 03 → 04 → 07.
4. Building the RN app: 05 → 06.
5. Running the file analysis system: 08 → 00.

## Requirement ID spaces

| Prefix | Area |
|---|---|
| `R-mx-` | Media plane (bridge) |
| `R-fc-` | Focus |
| `R-xs-` | XMPP server |
| `R-pr-` | Protocol crate |
| `R-tp-` | Topology rules |
| `R-cl-` | Client (RN/Nitro) |
| `R-ar-` | Workspace architecture |

## Status

M0. Documents 00-08 approved on 2026-10-15. Next step: M1 workspace skeleton and the `protocol` crate, fed by the analysis system of document 08.
