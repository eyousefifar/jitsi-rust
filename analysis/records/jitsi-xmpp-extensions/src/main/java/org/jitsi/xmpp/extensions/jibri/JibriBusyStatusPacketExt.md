---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriBusyStatusPacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/JibriBusyStatusPacketExt.java
lang: java
loc: 117
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["busy-status@http://jitsi.org/protocol/jibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri/status-presence.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriStatusPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
---

## Purpose

The busy-status presence extension jibri publishes in the brewery MUC: `<busy-status xmlns='http://jitsi.org/protocol/jibri' status='idle|busy|undefined'/>` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriBusyStatusPacketExt.java:38-45). The class doc defines the meaning: `idle` means usable for recording, `busy` means recording or otherwise not to be disturbed (lines 23-31).

## In the system

`JibriStatusPacketExt` nests it as a child and reads it in `isAvailable` (jitsi-xmpp-extensions:.../JibriStatusPacketExt.java:61-69, 87-91). jibri builds it from `ComponentBusyStatus` in `JibriStatusExts.toBusyStatusExt` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:30-34, 49-61); the Kotlin mirror record is [[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]. jicofo consumes availability through `JibriDetector.onInstanceStatusChanged`, which feeds `isAvailable` into bridge-free jibri selection (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt:99-121). Parse registration is jicofo-side only (jicofo Smack.kt:107); jibri constructs but does not register (jibri XmppApi.kt:143-148 registers only `JibriStatusPacketExt`, `BadRequestPacketExt`, `RecordingParamsPacketExt`, `JibriIqProvider`).

## Behavior notes

1. Element `busy-status`, namespace of `JibriIq`, single attribute `status` (jitsi-xmpp-extensions:.../JibriBusyStatusPacketExt.java:38-45).
2. `BusyStatus` enum serializes lowercase `idle`, `busy`, `undefined` (JibriBusyStatusPacketExt.java:74-91).
3. Parse is lenient like the health status: empty or null gives `UNDEFINED`, unknown strings give `UNDEFINED`, matching is case-insensitive via `valueOf(upper)` (JibriBusyStatusPacketExt.java:102-115).
4. There is no `EXPIRED` wire value. jibri's internal `EXPIRED` must never reach this mapping; `toBusyStatusExt` throws on it and presence publication filters it out (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:30-34, 68-71).
5. Availability is computed by the parent, not here: healthy + idle (JibriStatusPacketExt.java:87-91).

## Rust design

In `crates/protocol`: `struct BusyStatus { status: Busy }` with `enum Busy { Idle, Busy, Undefined }`. Lowercase serialization (fact 2); lenient parse to `Undefined` (fact 3); no EXPIRED variant (fact 4). The jibri-side mapping and the MUC suppression rule stay in the `recorder` crate ([[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt]] wire rule), so a Rust EXPIRED status can never be constructed into this type — mirror that by not offering a conversion path.

## Performance opportunities

None applies. One attribute per presence update, published on change only (docs/10-performance-playbook.md#5 items 1-5 trivially bounded).

## Tests and fixtures

No upstream unit test for this class (jitsi-xmpp-extensions test tree holds only the jibri provider test; verified by listing). Coverage through fixture `jibri/status-presence.xml`: presence with `busy-status status='idle'` nested in `jibri-status`, plus an unknown-value variant parsing to `undefined` (fact 3) and the EXPIRED-absent invariant from fact 4 asserted as a type-level test.

## Open questions

none
