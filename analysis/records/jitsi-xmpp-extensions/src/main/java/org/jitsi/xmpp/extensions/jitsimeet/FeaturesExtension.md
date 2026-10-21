---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeaturesExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeaturesExtension.java
lang: java
loc: 37
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["features@jabber:client"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeatureExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

The `features` presence extension wrapper: a list of `feature` children carrying a client's capability strings in a MUC presence (jitsi-xmpp-extensions:.../FeaturesExtension.java:22-25; docs/04-protocol-reference.md#5).

## In the system

jicofo parses it through a generic provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:143-147) and reads the feature list for bot classification and jigasi detection ("we recognize jigasi by the existence of a feature extension", jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt:163-170). The client extracts the same structure from focus presence into a `Set<string>` (`_extractFeatures`, lib-jitsi-meet:modules/xmpp/ChatRoom.ts:436-452) and reacts to feature changes (ChatRoom.ts:458 onward).

## Behavior notes

1. Element `features`, namespace `jabber:client` (jitsi-xmpp-extensions:.../FeaturesExtension.java:24-25).
2. `getFeatureExtensions()` returns only direct children of type `FeatureExtension`; other children are invisible to consumers (jitsi-xmpp-extensions:.../FeaturesExtension.java:32-35).
3. Duplicate `feature` elements are preserved in the list; consumers dedupe into sets client-side (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:440-449).
4. The whole element is optional; jicofo treats a missing `features` as "not a bot, not jigasi" (jicofo:.../ChatRoomMemberImpl.kt:165-176).

## Rust design

`struct Features { features: Vec<Feature> }` in `crates/protocol`, serialize children in order. Consumers fold into a set themselves; keep the Vec to preserve wire order for round-trip tests (R-pr-002). Missing element maps to `Option<Features>` so the "absent means not a bot" rule (fact 4) stays explicit at the call site.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store the feature set as a sorted small vector; dedupe on insert | One scan instead of set hashing per presence parse | low | Checklist item 1: every occupant presence in every room carries this element (docs/10 gate M5: 500 joins/s). |

## Tests and fixtures

No upstream test. Fixture (`muc/`): presence with `features` carrying two `feature` children and one with an empty `features` element, pinning facts 1-3.

## Open questions

none.
