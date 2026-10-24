---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/VideoMutedExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/VideoMutedExtension.java
lang: java
loc: 69
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["videomuted@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AudioMutedExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---
## Purpose

The `videomuted` presence extension: one client's video mute state in a MUC presence. Namespace `jabber:client`, element `videomuted`, boolean in the element text (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/VideoMutedExtension.java:32-37). It is the video twin of `AudioMutedExtension`.

## In the system

Clients publish it in presence; jicofo parses it as the fallback when the newer `SourceInfo` JSON is absent (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt:135), after registering a generic provider in its Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:166-168). The client `SignalingLayerImpl` listens to the same node to update remote media info (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts:126, 360; ChatRoom caches the node at modules/xmpp/ChatRoom.ts:2399).

## Behavior notes

1. `isVideoMuted()` returns `Boolean.valueOf(getText())`: text "true" is true, every other text (and a missing body, which reads as null) is false (jitsi-xmpp-extensions:.../VideoMutedExtension.java:52-55; getText at AbstractPacketExtension.java:482-485). `Boolean.valueOf(null)` is false, so the return is never null despite the `Boolean` type.
2. `setVideoMuted(null)` writes the literal string "false" (jitsi-xmpp-extensions:.../VideoMutedExtension.java:63-68).
3. jicofo defaults a missing extension to `true` (muted) — the opposite of the parse default in fact 1 (jicofo:.../ChatRoomMemberImpl.kt:135).
4. Parsing uses the generic `DefaultPacketExtensionProvider`, so any child elements or extra attributes are accepted and ignored (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:166-168; R-pr-003).

## Rust design

One `VideoMuted { muted: bool }` presence extension in `crates/protocol` with the same text-body wire shape. Parse leniently per fact 1 (any non-"true" text is false). The port pairs with `AudioMutedExtension`; share one generic `TextBodyBoolExtension` implementation parameterized by element name.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: a small presence body parsed once per presence update, not per packet. No locks, syscalls, or allocations worth counting. |

## Tests and fixtures

No upstream unit test for this class; `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt` exercises the jicofo parse path, and the `muc/` presence fixtures (shared with AudioMutedExtension) cover the wire shape.

## Open questions

1. Whether any sender puts the value in an attribute instead of the text body; the class has no attribute slot. Resolve with a stock-client presence capture. blocked: needs a stock-client presence capture
