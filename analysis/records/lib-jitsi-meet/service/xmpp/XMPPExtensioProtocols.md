---
id: lib-jitsi-meet:service/xmpp/XMPPExtensioProtocols.ts
repo: lib-jitsi-meet
path: service/xmpp/XMPPExtensioProtocols.ts
lang: ts
loc: 75
kind: source
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: [Jingle, source@urn:xmpp:jingle:apps:rtp:ssma:0]
rust_crates: []
perf_items: 0
tests_to_port: ["none"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SDPDiffer.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
---
## Purpose

The `XEP` enum: the XML namespaces of every protocol the client's Jingle layer speaks.

## In the system

Consumed by `modules/sdp/SDP.ts`, `modules/sdp/SDPDiffer.ts`, `modules/xmpp/JingleSessionPC.ts`, and `modules/xmpp/JingleHelperFunctions.ts` when building and parsing Jingle XML.

## Behavior notes

1. Thirteen namespace constants: `urn:xmpp:jingle:1`, `urn:xmpp:jingle:apps:rtp:1` (+audio/video), `urn:xmpp:jingle:apps:grouping:0`, `urn:xmpp:jingle:apps:dtls:0`, `urn:xmpp:jingle:transports:ice-udp:1`, `urn:xmpp:jingle:apps:rtp:rtcp-fb:0`, `urn:xmpp:jingle:apps:rtp:rtp-hdrext:0`, `urn:xmpp:jingle:transports:dtls-sctp:1`, `urn:xmpp:jingle:apps:rtp:ssma:0`, and `urn:xmpp:rayo:client:1` (lib-jitsi-meet:service/xmpp/XMPPExtensioProtocols.ts:9-74).
2. Every value matches a XEP cited in the JSDoc and in docs/04 section 2; `ssma:0` is the source-attributes namespace the bridge channel and Jingle sources use.

## Rust design

Port as namespace constants in `crates/protocol`; they are the exact bytes on every Jingle stanza, so a single shared definition prevents typos across crates. This file is the client-side witness of the protocol inventory in docs/04 sections 2-3.

## Performance opportunities

None applies. Constant strings (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated spec; the SDP-to-Jingle fixtures (SDP.spec) exercise the namespaces end to end.

## Open questions

none.
