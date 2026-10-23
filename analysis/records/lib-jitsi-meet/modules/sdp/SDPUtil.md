---
id: lib-jitsi-meet:modules/sdp/SDPUtil.ts
repo: lib-jitsi-meet
path: modules/sdp/SDPUtil.ts
lang: ts
loc: 981
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["SourceInfo presence", "jingle session-initiate"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPDiffer.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts]]"
---
## Purpose

`SDPUtil` is the bag of SDP line parsers and filters used by the translator: m-line parsing, ICE candidate parsing, and the source-signaling attribute parsers (lib-jitsi-meet:modules/sdp/SDPUtil.ts:14-981).

## In the system

Called from `SDP`, `SDPDiffer`, and the RTC module. Stateless functions plus a few helpers.

## Behavior notes

1. `parseMID` extracts the mid from an `a=mid:` line (lib-jitsi-meet:modules/sdp/SDPUtil.ts:569-570).
2. `parseMSIDAttribute` reads the `msid` ssrc attribute lines that carry track identity (lib-jitsi-meet:modules/sdp/SDPUtil.ts:600).
3. `parseSourceNameLine` and `parseVideoTypeLine` read the source-name (`name` ssrc attribute) and video-type attributes that source-based signaling adds to the SDP; these are how remote source names reach the signaling layer from an offer or answer (lib-jitsi-meet:modules/sdp/SDPUtil.ts:770-790).
4. The candidate parser covers `component`, `foundation`, `priority`, `tcptype`, and `rel-addr`/`rel-port` fields consumed by jingle candidate translation (lib-jitsi-meet:modules/sdp/constants.ts:13-28 shapes).

## Rust design

No port. Behavior reference for the `protocol` crate's SDP parsing helpers. The source-name and video-type attribute spellings are wire-critical: the bridge generates them and the focus relies on them for source-name matching.

## Performance opportunities

None applies. Line parsing at renegotiation frequency (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `SDPUtil.spec.ts` (other agent's batch). No new fixtures required beyond the SDP record's fixture.

## Open questions

none
