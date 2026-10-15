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
