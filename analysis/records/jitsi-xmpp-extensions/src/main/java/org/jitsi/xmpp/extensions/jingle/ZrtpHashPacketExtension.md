---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ZrtpHashPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/ZrtpHashPacketExtension.java
lang: java
loc: 95
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["zrtp-hash@urn:xmpp:jingle:apps:rtp:zrtp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/DtlsFingerprintPacketExtension.java]]"
---

## Purpose

The `zrtp-hash` element of XEP-0262 (a deferred XEP): carries a ZRTP hello hash plus the ZRTP version, letting peers bind ZRTP to the signaling channel (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ZrtpHashPacketExtension.java:20-41).

## In the system

Registered at JingleIQProvider.java:93-98. No producer or consumer exists in jicofo, jitsi-videobridge, jibri, or jigasi (repo-wide grep over those trees finds only the provider registration). Clients using libwebrtc ZRTP options may include it in offers/accepts; the server stack needs only parse tolerance so the element does not break content parsing (R-pr-003). The DTLS-SRTP path the servers actually negotiate is the `fingerprint` element ([jitsi-xmpp-extensions:.../DtlsFingerprintPacketExtension.java]).

## Behavior notes

1. Element `zrtp-hash`, namespace `urn:xmpp:jingle:apps:rtp:zrtp:1` (ZrtpHashPacketExtension.java:31-36).
2. One attribute: `version`, the ZRTP version string of the creating implementation (ZrtpHashPacketExtension.java:41, 59-74).
3. The hash value is the element text: `getValue`/`setValue` delegate to the base text field (ZrtpHashPacketExtension.java:81-94).
4. The javadoc itself marks the XEP "currently deferred" (ZrtpHashPacketExtension.java:21-23).

## Rust design

`struct ZrtpHash { version: Option<String>, value: Option<String> }` in `crates/protocol`. Parse-and-preserve only; no server logic maps it to DTLS or ZRTP state.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One small text element per negotiation at most; never present in current Jitsi signaling. |

## Tests and fixtures

No upstream test. One round-trip case in the `jingle/session-initiate.xml` fixture family with a populated `zrtp-hash` (version attribute + text), asserting byte-stable re-serialization (R-pr-002).

## Open questions

- none.
