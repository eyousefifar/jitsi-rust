---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java
lang: java
loc: 152
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["dial@urn:xmpp:rayo:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/rayo/DialIqProviderTest.java"]
fixtures_needed: ["xmpp/rayo-dial.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
---
## Purpose

Rayo XEP-0327 `dial` IQ: attributes `from` (source) and `to` (destination), empty element, namespace `urn:xmpp:rayo:1` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java:25-35). The SIP dial-out request the focus forwards to jigasi.

## In the system

jicofo's `JigasiIqHandler` is an `AbstractIqHandler<DialIq>`: client dial requests arrive here, get copied and re-addressed to a jigasi MUC member (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt:44-47, 160). Registered via `RayoIqProvider.registerRayoIQs()` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:155; jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java:295).

## Behavior notes

1. Attribute names are `from`/`to`, not `src`/`dst` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java:30-31, 92-96).
2. `optAttribute` omits either attribute when null (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java:92-96); the provider rejects an empty/missing `to` by returning null (RayoIqProvider fact 2).
3. `DialIq(original)` copy constructor clones source and destination for the focus's re-addressing path (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java:44-49).

## Rust design

`crates/protocol::rayo::DialIq { from: Option<String>, to: String, headers: Vec<Header> }`. Serialize with fact 1's attribute names; parse rejects empty `to` as `MissingDestination` (matching the provider's null return, distinguishable from a wrong-namespace fall-through).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one IQ per SIP dial action, tiny element. |

## Tests and fixtures

Port `DialIqProviderTest.java` (round-trip + provider). Fixture `xmpp/rayo-dial.xml`: dial with both attributes, dial missing `to`, dial with headers.

## Open questions

none.
