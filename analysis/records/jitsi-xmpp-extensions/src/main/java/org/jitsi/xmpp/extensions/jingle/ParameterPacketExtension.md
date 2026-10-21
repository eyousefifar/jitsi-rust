---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ParameterPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/ParameterPacketExtension.java
lang: java
loc: 109
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["parameter@urn:xmpp:jingle:apps:rtp:1", "parameter@urn:ietf:params:xml:ns:source"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtensionTest.java"]
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PayloadTypeUtil.kt]]"
---

## Purpose

The XEP-0167 `parameter` element: one `name`/`value` attribute pair. It is the generic key-value child used by `payload-type` (codec format parameters), `rtp-hdrext` (the `attributes` value), and, under a second registration, `source` (ssma parameters).

## In the system

Registered twice in `JingleIQProvider`: once in the RTP description namespace (JingleIQProvider.java:59-64) and once in the source namespace (JingleIQProvider.java:238-246). `PayloadTypePacketExtension` holds a list of them as children (PayloadTypePacketExtension.java:241-258); `RTPHdrExtPacketExtension` stores its `attributes` value as exactly one `parameter` child named `attributes` (RTPHdrExtPacketExtension.java:182-214). The bridge deserializes payload-type parameters into a name-keyed map and drops unnamed ones with a warning (jitsi-videobridge:.../util/PayloadTypeUtil.kt:67-87).

## Behavior notes

1. Element `parameter` in the RTP description namespace (`urn:xmpp:jingle:apps:rtp:1`); the same class serves the source namespace via the second registration (ParameterPacketExtension.java:30-36; JingleIQProvider.java:238-246).
2. `name` and `value` are plain string attributes; both setters overwrite (ParameterPacketExtension.java:75-108).
3. A convenience constructor sets both (ParameterPacketExtension.java:62-68).
4. XEP-0167 requires name and value, but lib-jitsi-meet's SDP translation can emit a value with no name; the bridge ignores those (PayloadTypeUtil.kt:71-86).

## Rust design

`pub struct Parameter { name: Option<String>, value: Option<String> }` in `crates/protocol`, serialized in the namespace of its parent. Keep `name` optional: the wire can carry a nameless value (fact 4), and dropping it at parse time would lose information the bridge needs to warn about.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Two-attribute element; per-message cost is already minimal. |

## Tests and fixtures

Port `PayloadTypePacketExtensionTest` as the vehicle (it round-trips parameters inside payload types). Fixture `jingle/session-initiate.xml` must include a named parameter and a nameless one (fact 4) to pin the bridge's ignore-with-warning behavior.

## Open questions

- none.
