---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceProperties.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceProperties.java
lang: java
loc: 239
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["conference-properties@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 2
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
---
## Purpose

The `conference-properties` presence extension of the focus: an ordered key/value list describing conference-wide state (recording, creation time, octo, bridge count, visitor support, session restart) (jitsi-xmpp-extensions:.../ConferenceProperties.java:23-90; docs/04-protocol-reference.md#5). Element `conference-properties`, namespace `http://jitsi.org/protocol/focus`; children are `ConferenceProperty` elements named `property` with `key`/`value` attributes.

## In the system

jicofo owns the values: `JitsiMeetConferenceImpl` seeds them at presence assembly (support-terminate-restart, visitors-enabled; jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:646-661), updates counts on change and republishes the whole element via `setPresenceExtension` (jicofo:.../JitsiMeetConferenceImpl.java:691-707, 161, 360, 721-723). The client consumes it in the presence switch and emits `CONFERENCE_PROPERTIES_CHANGED` with a key/value map (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1132-1146). Note the name clash: `<property>` children also appear in the `conference` IQ ([ConferenceIq.md](ConferenceIq.md)) but with `name`/`value` attributes, not `key`/`value`.

## Behavior notes

1. Property keys defined here: `audio-recording-enabled`, `created-ms`, `octo-enabled`, `bridge-count`, `visitors-enabled`, `visitor-count`, `visitor-codecs`, `support-terminate-restart` (jitsi-xmpp-extensions:.../ConferenceProperties.java:47-90).
2. `addProperty`/`put` first remove every existing property with the same key, then append — one value per key, insertion order for survivors (jitsi-xmpp-extensions:.../ConferenceProperties.java:132-149).
3. `put` with a null key throws `NullPointerException` via `Objects.requireNonNull` (jitsi-xmpp-extensions:.../ConferenceProperties.java:156-158).
4. `getProperties` returns `getChildExtensionsOfType(ConferenceProperty.class)` — a fresh filtered list per call (jitsi-xmpp-extensions:.../ConferenceProperties.java:121-124).
5. `clone` deep-copies the extension and each property; Smack requires it because stanzas are immutable once sent (jitsi-xmpp-extensions:.../ConferenceProperties.java:97-108).
6. `ConferenceProperty` is `property` under the same namespace, attributes `key` and `value`, both plain strings (jitsi-xmpp-extensions:.../ConferenceProperties.java:182-237).
7. jicofo reads the previous value from `put` and only republishes presence when the value changed (jicofo:.../JitsiMeetConferenceImpl.java:691-694).
8. The client folds children into a map by `attributes.key` and keeps the last duplicate (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1135-1144).

## Rust design

`struct ConferenceProperties { properties: IndexMap<String, String> }` in `crates/protocol` — an insertion-ordered map reproduces fact 2's replace-in-place semantics with O(1) put and stable order; serialize one `<property key value>` per entry. `put` returns the old value (fact 7) so `crates/focus` keeps its publish-on-change rule. Parse accepts unknown keys verbatim (R-pr-003) and preserves arrival order for round-trip tests (R-pr-002). No `clone` plumbing: Rust ownership replaces fact 5.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Ordered map instead of remove-and-append list scan | put becomes O(1) instead of O(n) with a list copy per call | low | Checklist item 1: jicofo republishes on every visitor-count change (jicofo:.../JitsiMeetConferenceImpl.java:161, 360); large visitor rooms make n and rate grow together. |
| Serialize the element once per change, reuse the string for all recipient fan-out | One serialization per update instead of per peer | low | Checklist item 2: presence fan-out to N occupants shares the same bytes; matches upstream's single shared instance (fact 5 intent). |

## Tests and fixtures

No upstream test. Fixture (`muc/`): a focus presence with `conference-properties` carrying several keys, a same-key replacement (fact 2), and an unknown key (fact R-pr-003). Round-trip against the Rust model.

## Open questions

1. Full set of keys any client reads: the class pins eight, but jicofo may write others through the generic path (jicofo:.../JitsiMeetConferenceImpl.java:708). Resolve when porting `JitsiMeetConferenceImpl` and grep its `setConferenceProperty` calls. resolved: keys jicofo writes beyond the class-pinned set: KEY_VISITOR_COUNT (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:158-164), KEY_VISITOR_CODECS (:357-363), KEY_SUPPORTS_SESSION_RESTART (:646-650), KEY_VISITORS_ENABLED (:652-656)
