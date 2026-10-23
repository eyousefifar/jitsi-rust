---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java
lang: java
loc: 219
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: medium
requirements: [R-pr-001]
touchpoints: ["dial@urn:xmpp:rayo:1", "ref@urn:xmpp:rayo:1", "hangup@urn:xmpp:rayo:1", "header@urn:xmpp:rayo:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/rayo/RefIqProviderTest.java"]
fixtures_needed: ["xmpp/rayo-dial.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HangUp.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
---
## Purpose

Namespace holder and provider for the rayo IQ family: `urn:xmpp:rayo:1`; dispatches `dial`, `ref`, `hangup` and parses `header` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java:30-63). Both jicofo and jigasi call `registerRayoIQs()` at boot.

## In the system

jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:155; jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java:295.

## Behavior notes

1. Namespace gate first: non-rayo namespace returns null (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java:84-88).
2. `dial` without a non-empty `to` returns null — same fall-through signal as a wrong namespace, indistinguishable to the router (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java:91-99). Same rule for `ref` without `uri` (lines 100-107).
3. `hangup` parses to an empty IQ; any other element returns null (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java:108-114).
4. `header` children parse `name`/`value` attributes and attach at the header's END_ELEMENT (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java:145-183).
5. A commented-out `End`/`Reason` handling block is dead code — `end` elements are not parsed despite `EndExtension` existing (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java:108-111, 186-197).

## Rust design

`fn parse_rayo_iq(input) -> Result<RayoIq, RayoParseError>` with `RayoIq` enum `Dial/Ref/Hangup`. Fact 2 becomes a distinct error variant (fix the upstream conflation; callers can still treat it as fall-through). Do not port fact 5's dead block; `EndExtension` is recorded separately as presence-only.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one small IQ per SIP call control action. |

## Tests and fixtures

Port `RefIqProviderTest.java`; `DialIqProviderTest` listed under DialIq. Shared fixture `xmpp/rayo-dial.xml`.

## Open questions

none.
