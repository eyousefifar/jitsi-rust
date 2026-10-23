---
id: lib-jitsi-meet:modules/sdp/SDP.ts
repo: lib-jitsi-meet
path: modules/sdp/SDP.ts
lang: ts
loc: 1093
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: high
requirements: [R-cl-003]
touchpoints: ["jingle session-initiate", "urn:xmpp:jingle:1", "XEP-0320 DTLS-SRTP", "XEP-0176 ICE-UDP"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/sdp-to-jingle-sample"]
links:
  - "[[lib-jitsi-meet:modules/sdp/SDPUtil.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPDiffer.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SdpTransformUtil.ts]]"
---
## Purpose

`SDP` is the bidirectional SDP-to-Jingle translator used by `JingleSessionPC`: it parses an SDP blob into session and media sections, converts to and from `jingle` IQ payloads, and carries test flags for candidate stripping and forced ICE failure (lib-jitsi-meet:modules/sdp/SDP.ts:24-60).

## In the system

Constructed by `TraceablePeerConnection` and `JingleSessionPC` on every local/remote description. `toJingle` serializes the local offer or answer; `jingle2media`-style parsing consumes the remote side into jingle content elements.

## Behavior notes

1. The translator walks jingle with namespace-scoped queries: `payload-type`, `rtp-hdrext` (`XEP-0293`), `ssrc-group` and `source` (`XEP-0339`), `fingerprint` (`XEP-0320`), and `candidate` (`XEP-0176`) (lib-jitsi-meet:modules/sdp/SDP.ts:488-600). These are the exact wire elements the `protocol` crate models.
2. `getMediaSsrcMap` reduces all m-lines into `Map<mLineIndex, IMediaInfo>` with `ssrcs`, `ssrcGroups`, `mid`, and media type; it is the input for `SDPDiffer` and source matching (lib-jitsi-meet:modules/sdp/SDP.ts:379).
3. Test flags live on the object: `failICE` rewrites candidate IPs to `1.1.1.1`, and `removeTcpCandidates`/`removeUdpCandidates` drop candidate types during jingle translation (lib-jitsi-meet:modules/sdp/SDP.ts:45-60).
4. Bundle-only m-lines are marked and handled during conversion (lib-jitsi-meet:modules/sdp/SDP.ts:315).

## Rust design

No port. Behavior reference. The `protocol` crate's Jingle model must round-trip this translation for stock-client compatibility; the acceptance test is byte-level SDP regeneration from the same jingle (the upstream `SDP.spec.ts` vectors are the basis). Risk high: any attribute-order or default-value drift breaks offer/answer with stock peers.

## Performance opportunities

None applies. SDP translation happens once per offer/answer, not per packet; string work at renegotiation frequency is acceptable (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `SDP.spec.ts` (1783 lines of vectors, other agent's batch). Fixture `jingle/sdp-to-jingle-sample`: one real offer SDP plus its jingle XML from a stock session, required before the protocol crate's translator passes.

## Open questions

1. Whether `toJingle` preserves candidate attribute order exactly; resolve by diffing regenerated SDP against the fixture.
