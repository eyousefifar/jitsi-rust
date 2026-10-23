---
id: lib-jitsi-meet:modules/sdp/SDPDiffer.ts
repo: lib-jitsi-meet
path: modules/sdp/SDPDiffer.ts
lang: ts
loc: 126
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["SourceInfo presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPUtil.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
---
## Purpose

`SDPDiffer` compares the source sets of two SDPs (usually remote versus current) and produces the new sources as structured media/ssrc objects (lib-jitsi-meet:modules/sdp/SDPDiffer.ts:12-15).

## In the system

Used by `TraceablePeerConnection` when a remote description arrives, to find newly signaled sources for track creation.

## Behavior notes

1. The diff is per m-line index: for each source in the other SDP absent from ours, it collects the ssrc lines (lib-jitsi-meet:modules/sdp/SDPDiffer.ts:39-51).
2. Each new source is enriched by parsing its ssrc lines for source name, video type, and MSID via `SDPUtil` (lib-jitsi-meet:modules/sdp/SDPDiffer.ts:69-94).

## Rust design

No port. Behavior reference. In the source-name world the bridge signals sources in presence, and this SDP-diff path remains the fallback for peers that signal sources only in SDP.

## Performance opportunities

None applies. Diff at renegotiation frequency over small maps (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `SDPDiffer.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
