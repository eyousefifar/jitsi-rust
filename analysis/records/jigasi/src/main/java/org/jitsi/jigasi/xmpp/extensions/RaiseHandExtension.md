---
id: jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/RaiseHandExtension.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/xmpp/extensions/RaiseHandExtension.java
lang: java
loc: 58
kind: source
priority: 1
target: sip
subsystem: sip.protocol
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["jitsi_participant_raisedHand (presence extension)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc-presence/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AudioModeration.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
---
## Purpose

`RaiseHandExtension` is the `<jitsi_participant_raisedHand/>` presence extension. Jigasi uses it to raise or lower the hand for the SIP participant, both for AV-moderation speak requests and for visitor promotion requests (RaiseHandExtension.java:23-27).

## In the system

`AudioModeration` keeps one static lower-hand instance to strip from the default presence set and sends a raised hand (timestamp text) when the SIP side requests to speak (AudioModeration.java:108-112, 483). As a visitor, a raised hand is the promotion request the focus's `VisitorsManager` answers (jicofo record; the reply is `VisitorsPromotionResponseExtension`).

## Behavior notes

1. Element `jitsi_participant_raisedHand`, namespace `jabber:client` (RaiseHandExtension.java:32-37). The client namespace on a presence extension is unusual but load-bearing; clients match on it.
2. `setRaisedHandValue(true)` sets the element text to the current wall-clock milliseconds; `false` sets the text to null, which clears it (RaiseHandExtension.java:52-57).
3. The timestamp matters: the focus uses presence ordering/freshness of raised hands; jigasi does not read the value back. Unverified: exact client-side interpretation of the timestamp.
4. `AudioModeration` mutates presence by removing the static instance and sending a fresh raised-hand extension (AudioModeration.java:476-483).

## Rust design

Model in `crates/protocol` as `RaisedHand { timestamp_ms: Option<u64> }` with parse/serialize (R-pr-001): `<jitsi_participant_raisedHand>1699...</jitsi_participant_raisedHand>` or the empty element when lowered. Keep namespace `jabber:client` exactly (fact 1). Round-trip test with a captured presence in `muc-presence/`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | One small element per presence change; not a hot path. |

## Tests and fixtures

No upstream test. Add a Rust round-trip test: raised (text = millis), lowered (no text), and the exact namespace (facts 1-2). Fixture: one presence stanza with the extension inside `muc-presence/`.

## Open questions

1. Whether lowering the hand must remove the element entirely versus sending it with empty text; upstream relies on Smack's null-text serialization (fact 2). Resolve from a captured stock-client presence before writing the serializer. blocked: needs live capture or deployment survey — not statically answerable

## 