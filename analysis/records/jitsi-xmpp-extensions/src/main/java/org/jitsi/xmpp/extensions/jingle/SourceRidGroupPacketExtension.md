---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceRidGroupPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/SourceRidGroupPacketExtension.java
lang: java
loc: 35
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["rid-group@urn:xmpp:jingle:apps:rtp:ssma:0"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---
## Purpose

The `rid-group` element: same shape as `ssrc-group`, different element name, used to carry `a=simulcast` lines from unified-plan SDP (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceRidGroupPacketExtension.java:18-35).

## In the system

Registered for element `rid-group` in the ssma namespace (JingleIQProvider.java:238-241). A repo-wide grep finds no other consumer in jicofo or jitsi-videobridge: the bridge's simulcast handling reads `ssrc-group`/`source` ([jitsi-xmpp-extensions:.../SourceGroupPacketExtension.java]), and rid-based signaling reaches the bridge through source `rid` attributes instead (unverified which element carries rid upstream of the source record).

## Behavior notes

1. Element `rid-group`, namespace inherited from `SourceGroupPacketExtension` (`urn:xmpp:jingle:apps:rtp:ssma:0`); the subclass passes only the element name to the parent constructor (SourceRidGroupPacketExtension.java:24-34; SourceGroupPacketExtension.java:86-89).
2. No fields, no overrides: semantics and sources behave exactly as the base class (SourceRidGroupPacketExtension.java:31-35).
3. Semantics of a rid-group would still be the `semantics` attribute of the base; upstream sets none here (unverified — no producer exists in the server stack).

## Rust design

No new type. One `SourceGroup` struct with an element-name discriminator (`ssrc-group` vs `rid-group`) on the wire model, mirroring the candidate-namespace approach of the candidate records. Parsing accepts both element names into the same type (R-pr-001); serialization preserves the original element name.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Unused element in the server stack; parse-tolerance only. |

## Tests and fixtures

No upstream test. One round-trip case in the `jingle/session-initiate.xml` fixture family: a `rid-group` with two sources parses into the shared struct and re-serializes under the same element name (R-pr-002).

## Open questions

1. Which upstream component actually emits `rid-group` (probably lib-jitsi-meet unified-plan translation). Resolve during the M2 client conformance replay; until then the port keeps parse support only. resolved: lib-jitsi-meet emits rid-group in the unified-plan simulcast translation (lib-jitsi-meet:modules/sdp/SDP.ts:920-924, SIM semantics under XEP.SOURCE_ATTRIBUTES)
