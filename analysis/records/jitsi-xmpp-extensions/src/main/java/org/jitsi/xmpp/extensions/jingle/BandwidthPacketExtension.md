---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/BandwidthPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/BandwidthPacketExtension.java
lang: java
loc: 96
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["bandwidth@urn:xmpp:jingle:apps:rtp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

Model for the `bandwidth` child of an RTP `description` element (XEP-0167 SDP `b=` mapping). It carries one optional `type` attribute and one text value.

## In the system

`RtpDescriptionPacketExtension` holds one optional instance and re-emits it in its child list (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java:65-68, 197-199, 227). No jicofo or jitsi-videobridge main-tree code writes or reads it (grep returned no matches). jitsi-hammer keeps its own copy, `NewBandwidthPacketExtension` (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewRtpDescriptionPacketExtension.java:69).

## Behavior notes

1. Element name `bandwidth`; namespace constant borrows the RTP description namespace `urn:xmpp:jingle:apps:rtp:1` (BandwidthPacketExtension.java:32-38).
2. The instance is built with a null own namespace, so on the wire it inherits the enclosing description element's namespace (BandwidthPacketExtension.java:50).
3. `type` is a free string, usually an SDP `bwtype` such as `AS` or `TIAS` (BandwidthPacketExtension.java:43, 57-75).
4. The bandwidth value is the element text, kept as a string (BandwidthPacketExtension.java:82-95).
5. `JingleIQProvider` registers providers for the other RTP children but not for `bandwidth` (absent from JingleIQProvider.java:44-247). `DefaultPacketExtensionProvider` silently drops children without a provider, so a client-sent `bandwidth` element never reaches the typed description model on the server side (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:115-127). Unverified: whether any other component registers it at runtime.

## Rust design

Plain struct in `crates/protocol`: `pub struct Bandwidth { pub bwtype: Option<String>, pub value: Option<String> }`, serialized inside the RTP description model. Keep fact 5 in mind: upstream servers drop this element on parse. The port models the type (R-pr-001) but the offer relay path should keep upstream's effective behavior unless a fixture proves clients depend on echo; see `Open questions`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Pure data class; per-message not per-packet; no locks or syscalls (docs/10#5 items 1-4). |

## Tests and fixtures

No upstream test exists for this class (only `PayloadTypePacketExtensionTest` covers the jingle package). Per docs/11 section 3.1 rule 2, coverage moves to the R-pr-002 round-trip fixture: extend `jingle/session-initiate.xml` with a `bandwidth` child and assert the chosen parse behavior.

## Open questions

- Confirm at fixture time that stock clients never need `bandwidth` echoed. A libwebrtc SDP-to-Jingle capture resolves it. Until then the port drops it on parse, matching upstream.
