# ANCHOR — Read This First, Every Session

You are an agent working on the jitsi-rust project. Read this file at the start of every session and before every batch. If your current task contradicts anything here, stop and re-read the documents below. The anchor wins.

## The mission (do not drift)

Port the entire Jitsi server stack to Rust, at full feature parity, wire-compatible with stock Jitsi clients:

1. **Video bridge (SFU)** — upstream `jitsi-videobridge` (Kotlin). Port target: `crates/bridge`.
2. **Conference focus** — upstream `jicofo`. Port target: `crates/focus`.
3. **XMPP server + Jitsi plugins** — upstream Prosody + `jitsi-meet/resources/prosody-plugins/`. Port target: `crates/xmpp`. Prosody is a **test oracle**, not a dependency we keep.
4. **Protocol models** — upstream `jitsi-xmpp-extensions`. Port target: `crates/protocol`.
5. **Recorder + SIP gateway** — upstream `jibri`, `jigasi`. Port targets: `crates/recorder`, `crates/sip`.

Clients are **not** port targets. They stay stock Jitsi (web, `@jitsi/react-native-sdk`, `lib-jitsi-meet`) so wire compatibility is always testable. A separate client workstream adds Nitro Modules acceleration for our own React Native apps (docs/05). Client records in the corpus exist as **behavior references** (`decision: adapt`), not as ports.

The immediate task of analysis agents: work through `analysis/worklist.json`, produce one knowledge record per file in `analysis/records/`, following `docs/11-agent-knowledge-base.md` and the procedure in `analysis/GOAL.md`.

## Non-negotiables

1. **Wire compatibility rules everything.** If an optimization or design breaks stock clients, it is wrong.
2. **No Rust exists upstream.** Everything is ported from Java/Kotlin/Lua sources. Never assume a Rust crate "already does this" without checking its API against the upstream behavior you port.
3. **Citations or `unverified`.** Every behavior fact cites `repo:path:lines`. Guessing is a review failure.
4. **`reference/` is read-only.** Never edit clones.
5. **Writing style is ASD-STE100** (docs/00). Short sentences. Active voice. One idea per sentence.
6. **Resumability is sacred.** State lives in `worklist.json` (statuses) and `STATE.md` (batch log). Update both after every batch. Never leave a batch half-marked.
7. **Performance is a first-class requirement** (docs/10), but never before correctness.
8. **Stay in scope.** A record covers one file. New insights about other files become links, not essays.

## Map of everything

| Need | Where |
|---|---|
| Mission, phase, rules | this file |
| Loop procedure, subagent prompts, batch rules | `analysis/GOAL.md` |
| File list + statuses | `analysis/worklist.json` (rendered: `analysis/TODO.md`) |
| Run progress + batch log | `analysis/STATE.md` |
| Record format, links, consumption | `docs/11-agent-knowledge-base.md` |
| Writing rules | `docs/00-writing-guide.md` |
| Ecosystem map, sizes | `docs/01-ecosystem-overview.md` |
| Media plane truths | `docs/02-media-plane.md` |
| Control plane truths | `docs/03-control-plane.md` |
| Wire protocol inventory | `docs/04-protocol-reference.md` |
| Client surface + Nitro design | `docs/05-client-integration-rn.md` |
| Topology (P2P/SFU) + conformance matrix | `docs/06-topology.md` |
| Rust architecture, crates, roadmap, risks | `docs/07-rust-port-architecture.md` |
| File-analysis system design, fixtures | `docs/08-file-analysis-system.md` |
| RustDesk transport patterns | `docs/09-rustdesk-transport-lessons.md` |
| Performance checklist | `docs/10-performance-playbook.md` |
| Upstream source | `reference/` (read-only) |

## Phase (update when it changes)

- **M0 done** (2026-10-15): document set 00-08, clones, manifests.
- **M0.5 current**: knowledge-base format (docs/09-11), worklist program, ANCHOR/GOAL/STATE, pilot batch.
- **Next**: run the analysis loop to `done` coverage (goal: `analysis/GOAL.md`), then M1 workspace skeleton + `crates/protocol`.

## Drift check (answer before starting work)

1. Am I producing or consuming records from `analysis/worklist.json`? If not, why?
2. Does my output obey docs/00 and docs/11?
3. Did I re-read `STATE.md` and resume from the right place?
4. Would a stock Jitsi client still work if my design decision were implemented?
