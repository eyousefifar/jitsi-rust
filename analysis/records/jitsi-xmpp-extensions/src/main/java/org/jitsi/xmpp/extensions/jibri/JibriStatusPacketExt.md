---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriStatusPacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/JibriStatusPacketExt.java
lang: java
loc: 92
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jibri-status@http://jitsi.org/protocol/jibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri/status-presence.xml", "jibri/status-presence-missing-children.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriBusyStatusPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthStatusPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
---
## Purpose

The overall jibri status presence extension: `<jibri-status xmlns='http://jitsi.org/protocol/jibri'>` wrapping one `busy-status` and one `health-status` child (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriStatusPacketExt.java:24-41). It is the brewery presence that tells jicofo whether a jibri instance is usable (docs/03-control-plane.md#3 step 17, brewery tracking R-fc-006).

## In the system

jibri publishes it: `XmppApi` registers the provider at start and rebuilds presence on every status change (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:143-153); the Kotlin builder is `JibriStatusExts.toJibriStatusExt` ([[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]] fact 4). jicofo consumes it: `JibriDetector` extends `BaseBrewery<JibriStatusPacketExt>` with element `jibri-status` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt:48-52) and copies `isAvailable` into per-instance state (JibriDetector.kt:99-121). Parse provider also registered by jicofo (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:106).

## Behavior notes

1. Element `jibri-status`, namespace of `JibriIq`; no own attributes (jitsi-xmpp-extensions:.../JibriStatusPacketExt.java:36-41).
2. Children accessed by type: `getBusyStatus`/`setBusyStatus` and `getHealthStatus`/`setHealthStatus` delegate to the generic child-extension list (JibriStatusPacketExt.java:61-79). Wire shape: one `busy-status` element and one `health-status` element ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriBusyStatusPacketExt.java]], [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthStatusPacketExt.java]]).
3. `isAvailable()` is `health == HEALTHY && busy == IDLE` (JibriStatusPacketExt.java:87-91). This conjunction is the wire-visible availability contract jicofo acts on (jicofo:.../JibriDetector.kt:99-112).
4. Parse/serialization asymmetry: attributes and text of children are set generically by `DefaultPacketExtensionProvider` ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]:91-93, 260-274), so a parsed instance's children exist only if the sender included them. If either child is missing, `isAvailable()` dereferences null and throws (JibriStatusPacketExt.java:89-90) — unverified on the Smack side whether `getChildExtension` can return null after a normal parse with absent children; treat missing children as a crash path in the port.
5. jibri's Kotlin builder always sets both children, so well-formed jibri presence always satisfies fact 4's assumption (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:49-61).

## Rust design

In `crates/protocol::jibri`: `struct JibriStatus { busy: Option<BusyStatus>, health: Option<HealthStatus> }` with `is_available(&self) -> bool` defined as `health == Some(Healthy) && busy == Some(Idle)` — missing children are `false`, not a panic. This is a deliberate hardening of fact 4: it changes no well-formed wire behavior (fact 5) and keeps stock jicofo semantics for the well-formed case. Children parse through the generic extension loop with unknown children ignored (R-pr-003).

## Performance opportunities

None applies. Two child elements per presence, sent on status change only; the MUC broadcast cost is judged in the [[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]] record (docs/10-performance-playbook.md#5 items 1-5 trivially bounded here).

## Tests and fixtures

No upstream unit test (verified by listing the jitsi-xmpp-extensions test tree). Fixtures: `jibri/status-presence.xml` — a brewery presence with both children (`busy-status status='idle'`, `health-status status='healthy'`), parsed `isAvailable == true`; `jibri/status-presence-missing-children.xml` — a presence with only one child, parsed `isAvailable == false` (the Rust hardening; upstream would throw, fact 4). Round-trip the well-formed case per R-pr-002.

## Open questions

1. Confirm whether Smack's `getChildExtension` after a real presence parse can return null for absent children (fact 4), i.e. whether upstream can actually crash on a one-child presence. Resolve by a live test against stock jicofo or by reading Smack's provider machinery when porting the XMPP stack. Currently unverified. blocked: Smack getChildExtension null behavior; needs Smack sources or a live one-child presence test
