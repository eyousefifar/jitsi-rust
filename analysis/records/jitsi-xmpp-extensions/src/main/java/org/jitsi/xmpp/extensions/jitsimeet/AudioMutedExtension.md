---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AudioMutedExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AudioMutedExtension.java
lang: java
loc: 70
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["audiomuted@jabber:client"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/VideoMutedExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AudioModeration.java]]"

---
## Purpose

The `audiomuted` presence extension: one client's audio mute state inside a MUC presence. Namespace `jabber:client`, element `audiomuted`, boolean in the element text (jitsi-xmpp-extensions:.../AudioMutedExtension.java:33-38; docs/04-protocol-reference.md#5).

## In the system

Clients write it into presence through the generic node path and read it back through presence listeners (`SignalingLayerImpl` registers `audiomuted`, lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts:111; ChatRoom caches legacy nodes, lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2373-2420). jicofo parses it as a fallback when the newer `SourceInfo` JSON is absent ("old format, still used by jigasi", jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt:120-124) after registering the provider in its Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:159-163).

## Behavior notes

1. `isAudioMuted()` returns `Boolean.valueOf(getText())`; text "true" is true, everything else (including missing text, which yields null) is false (jitsi-xmpp-extensions:.../AudioMutedExtension.java:53-56; getText null at AbstractPacketExtension.java:482-489).
2. `setAudioMuted(null)` writes the literal string "false", so a null never serializes (jitsi-xmpp-extensions:.../AudioMutedExtension.java:64-69).
3. jicofo defaults a missing extension to `true` (muted) — the opposite of the parse default in fact 1 (jicofo:.../ChatRoomMemberImpl.kt:123).
4. The value only changes audio-sender counters on a delta in jicofo (jicofo:.../ChatRoomMemberImpl.kt:127-131).
5. `VideoMutedExtension` is the same class with element `videomuted` (jitsi-xmpp-extensions:.../VideoMutedExtension.java:38).

## Rust design

Part of a shared "text boolean presence element" helper in `crates/protocol`: `(element_name, text: Option<String>)` with `parse_bool_text` matching fact 1. `audiomuted`/`videomuted` become two constants on the same type. Consumers decide their own absent-value default (fact 3), so the model must not fold it in. Preserve unknown-attribute tolerance of the generic provider (R-pr-003).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store as one byte enum instead of a `String` text field in the presence model | Smaller presence structs; presence storms parse many of these | low | Checklist item 1: docs/10 gate M5 join storms carry several such nodes per presence. Serialize back to "true"/"false" text on output. |

## Tests and fixtures

No upstream test for this class. Fixture (`muc/`): a MUC presence carrying `<audiomuted>true</audiomuted>` and one without the element, to pin facts 1 and 3 against jicofo's fallback semantics.

## Open questions

1. Whether any client writes `<audiomuted/>` with no text; parse then yields false (fact 1). Resolve with a stock-client presence capture. blocked: needs a stock-client presence capture
