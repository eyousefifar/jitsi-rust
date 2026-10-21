---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeatureExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeatureExtension.java
lang: java
loc: 34
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-003]
touchpoints: ["feature@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeaturesExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

One `<feature var='...'/>` child of the `features` presence extension: a capability string a client claims in a MUC presence (jitsi-xmpp-extensions:.../FeatureExtension.java:20-33; docs/04-protocol-reference.md#5 row `features`/`feature`).

## In the system

`FeaturesExtension` collects these children (jitsi-xmpp-extensions:.../FeaturesExtension.java:32-35). jicofo reads the `var` values to classify members: a feature value of `http://jitsi.org/protocol/jibri`, `.../jigasi`, or `.../transcriber` marks the member as that bot, but only when the member's domain is trusted (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt:165-190). jicofo registers parse providers for both elements (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:143-152). The client reads focus presence features to identify the focus (`_extractFeatures`, lib-jitsi-meet:modules/xmpp/ChatRoom.ts:436-452).

## Behavior notes

1. Element `feature`, namespace `jabber:client`, one attribute `var` (jitsi-xmpp-extensions:.../FeatureExtension.java:22-33).
2. There is no setter for `var` in this class beyond the generic attribute map; consumers read `var` as a string (jitsi-xmpp-extensions:.../FeatureExtension.java:30-33).
3. jicofo compares `var` values with `==` against three fixed URLs and gates the classification on `XmppConfig.trustedDomains` (jicofo:.../ChatRoomMemberImpl.kt:170-180).
4. An untrusted domain signaling jibri or jigasi logs a warning but does not classify (jicofo:.../ChatRoomMemberImpl.kt:181-190).

## Rust design

`struct Feature { var_: String }` in `crates/protocol`, child of the `features` element. Keep the attribute name `var` exactly. The trusted-domain classifier belongs to `crates/focus`; the protocol model stays a plain string holder so new feature strings need no schema change (R-pr-003).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one attribute per feature, a handful per presence, no arithmetic or I/O. |

## Tests and fixtures

No upstream test. Fixture (`muc/`): presence with `<features><feature var='http://jitsi.org/protocol/jigasi'/></features>`, shared with [FeaturesExtension.md](FeaturesExtension.md); it pins the wire shape jicofo's classifier depends on (fact 3).

## Open questions

none.
