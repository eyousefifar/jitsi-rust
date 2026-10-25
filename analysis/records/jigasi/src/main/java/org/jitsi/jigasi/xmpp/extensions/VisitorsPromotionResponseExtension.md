---
id: jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/VisitorsPromotionResponseExtension.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/xmpp/extensions/VisitorsPromotionResponseExtension.java
lang: java
loc: 61
kind: source
priority: 1
target: sip
subsystem: sip.protocol
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["promotion-response child of VisitorsIq (`jitsi:visitors`)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["visitors/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
---
## Purpose

`VisitorsPromotionResponseExtension` is the `<promotion-response/>` child of a `VisitorsIq`: the focus's answer to a visitor's raised-hand promotion request, carrying the target JID, username, and allow flag (VisitorsPromotionResponseExtension.java:23-27).

## In the system

`JigasiBundleActivator` registers a default provider for this element under the `VisitorsIq` namespace at startup (JigasiBundleActivator.java:208-212). `JvbConference`'s `VisitorIqHandler` reads it from an incoming `VisitorsIq` set and drives the promotion flow (JvbConference.java:2684-2687; full handler at 2673-2779, summarized as fact 5 of the `JvbConference` record). The producer side is the focus `VisitorsManager` (jicofo record).

## Behavior notes

1. Element `promotion-response`; namespace is `VisitorsIq.NAMESPACE`, imported from jitsi-xmpp-extensions. The clone does not contain that class; docs/04 lists the visitors namespace as `jitsi:visitors` (docs/04-protocol-reference.md section 3). Exact namespace string: `unverified`.
2. Attributes: `jid` and `username` as strings, `allow` parsed with `Boolean.parseBoolean` — anything but `"true"` is false (VisitorsPromotionResponseExtension.java:47-60).
3. The class is read-only: a default `DefaultPacketExtensionProvider` populates attributes; jigasi never builds one (JigasiBundleActivator.java:208-212).
4. In `JvbConference`, an allowed response restores the original room; the deny path leaves the visitor parked (JvbConference.java:2684-2687 and the handler flow at 2673-2779).

## Rust design

Model in `crates/protocol` next to the visitors IQ family (R-pr-001): `PromotionResponse { jid: Option<String>, username: Option<String>, allow: bool }` with strict `allow == "true"` semantics (fact 2). Parse must tolerate missing attributes. Round-trip test against a captured `VisitorsIq` set in the `visitors/` fixtures, which also settles the namespace (fact 1).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | One small element per promotion event; not a hot path. |

## Tests and fixtures

No upstream test. Add a Rust parse test: allow=true/false/missing, absent jid/username (facts 2, 4). Fixture (`visitors/`, shared with `JvbConference` and `WebsocketClient`): a full `VisitorsIq` set carrying `promotion-response`, both allow and deny variants.

## Open questions

1. The exact `VisitorsIq` namespace string and whether `promotion-response` also appears in IQ results vs sets. Resolve from a captured focus-to-jigasi promotion exchange before freezing the `visitors/` fixture. blocked: needs live capture or deployment survey — not statically answerable

## 