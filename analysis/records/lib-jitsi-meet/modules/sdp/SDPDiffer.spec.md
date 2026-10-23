---
id: lib-jitsi-meet:modules/sdp/SDPDiffer.spec.ts
repo: lib-jitsi-meet
path: modules/sdp/SDPDiffer.spec.ts
lang: ts
loc: 329
kind: test
priority: 2
target: client
subsystem: client.sdp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/sdp/SDPDiffer.spec.ts"]
fixtures_needed: ["jingle/source-add-remove/"]
links:
  - "[[lib-jitsi-meet:modules/sdp/SDPDiffer.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
---
## Purpose

Tests the SDP-to-Jingle diff that produces `source-add`/`source-remove` IQ payloads, including source names and FID groups.

## In the system

Karma unit test. It diffs two `SDP` objects, writes `toJingle` into a strophe `$iq`, and asserts the produced XML (lib-jitsi-meet:modules/sdp/SDPDiffer.spec.ts:11-330).

## Behavior notes

1. Added and removed sources carry the `name` attribute from the ssrc `name:` line, for example `a8f7g30-v0` (lib-jitsi-meet:modules/sdp/SDPDiffer.spec.ts:16-74).
2. An SSRC change on the same msid produces source-remove plus source-add (not a no-op), and unchanged SDP produces neither (lib-jitsi-meet:modules/sdp/SDPDiffer.spec.ts:76-219).
3. `getNewMedia` generates the complementary source set for the opposite direction, keyed on SSRC presence in the new SDP (lib-jitsi-meet:modules/sdp/SDPDiffer.spec.ts:283-330).

## Rust design

The source-add/source-remove Jingle XML is a wire element (docs/04, ssma source attributes; XEP-0339). The diff rules belong to `crates/protocol` as a reusable library: clients emit it, focus and the bridge consume it. Port the transform with the IQ fixtures.

## Performance opportunities

None applies. Per renegotiation (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the four diff cases into `crates/protocol` jingle tests. Fixture `analysis/fixtures/jingle/source-add-remove/` holds the input SDPs and expected XML.

## Open questions

none.
