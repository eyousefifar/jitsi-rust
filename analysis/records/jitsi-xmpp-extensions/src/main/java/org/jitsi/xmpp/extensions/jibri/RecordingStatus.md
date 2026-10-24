---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingStatus.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingStatus.java
lang: java
loc: 209
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jibri-recording-status@http://jitsi.org/protocol/jibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri/recording-status-presence.xml", "jibri/recording-status-error.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/StanzaErrorPE.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt]]"
---
## Purpose

The conference-MUC presence extension that broadcasts recording state to all participants: `<jibri-recording-status xmlns='http://jitsi.org/protocol/jibri' status='...' session_id='...' recording_mode='...' failure_reason='...' initiator='...'/>` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingStatus.java:25-61). The class doc maps the statuses: `UNDEFINED` not available, `OFF` stopped, `PENDING` starting, `ON` in progress (lines 29-34). It reuses `JibriIq`'s enums and attribute names.

## In the system

jicofo is the only producer. `JibriRecorder.publishJibriRecordingStatus` builds it on every session state change — status, failure reason, session id, `initiator` set to the initiator on `ON` and the terminator on `OFF`, plus the recording mode — and sends it as MUC presence (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt:152-190). Consumers are the conference clients (lib-jitsi-meet), not the server stack: no server-side parse registration exists (jicofo Smack.kt registers only status/bad-request/health providers; verified by grep). Wire context: docs/03-control-plane.md#3 step 17.

## Behavior notes

1. Element `jibri-recording-status`, jibri namespace; own attributes `status` and `initiator`; borrowed names `session_id`, `recording_mode`, `failure_reason` from `JibriIq` (RecordingStatus.java:41-61).
2. `getStatus`/`setStatus`, `getRecordingMode`/`setRecordingMode`, `getFailureReason`/`setFailureReason` reuse the `JibriIq` enums and their lenient case-insensitive parse (RecordingStatus.java:72-137; enum contracts in [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]] fact 3).
3. `setFailureReason(null)` is a no-op; the attribute is only written for a non-null reason (RecordingStatus.java:131-137). Same guard in `SipCallState`.
4. The error child is a wrapped Smack `StanzaError` held in a `StanzaErrorPE` ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/StanzaErrorPE.java]]): `getError` finds the first `StanzaErrorPE` child (RecordingStatus.java:143-160); `setError(error)` replaces or creates it, and `setError(null)` removes it (167-185).
5. The `initiator` field quirk: `setInitiator` writes both the attribute and a private field, but `getInitiator` reads only the field (193-208). The generic parser sets attributes, not fields ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java]]:86-91), so on a parsed instance `getInitiator()` returns null while the attribute exists. Unverified end-to-end, but it follows from the two citations; the wire value is what matters.
6. There is no `registerExtensionProvider` in this class: the producer-only role means no server needs to parse it (RecordingStatus.java:63-66; registration lists in jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:105-109 and jibri XmppApi.kt:143-152 omit it).
7. The initiator attribute carries the full JID of who started (and, per the jicofo producer, who terminated) the recording flow (RecordingStatus.java:53-61; jicofo:.../JibriRecorder.kt:180-186).

## Rust design

In `crates/protocol::jibri`: `struct RecordingStatus { status: Status, session_id: Option<String>, recording_mode: RecordingMode, failure_reason: Option<FailureReason>, initiator: Option<String>, error: Option<StanzaError> }`. Serialize with the borrowed attribute names (fact 1), lowercase enum strings (fact 2), failure reason only when present (fact 3). `error` maps to a nested `<error/>` element reusing the XMPP stanza-error serialization (fact 4). Fix fact 5 by design: store `initiator` only as the attribute, and expose `get_initiator()` from the parsed attribute map, so the Rust type has no set-but-unreadable state. Unknown children ignored (R-pr-003).

## Performance opportunities

None applies. One presence per session state change (a handful per recording); the MUC broadcast fan-out is the `focus` crate's concern, not this type's (docs/10-performance-playbook.md#5 items 1-5 trivially bounded).

## Tests and fixtures

No upstream unit test in this repo (test tree holds only the jibri provider test; verified by listing). Fixtures: `jibri/recording-status-presence.xml` — `ON` presence with `session_id`, `recording_mode='file'`, `initiator` set, round-trip per R-pr-002; `jibri/recording-status-error.xml` — `OFF` presence with `failure_reason='error'` and a nested `<error/>` child, parse and re-serialize. Risk:medium gate: assert fact 5's fixed behavior — a parsed instance exposes the initiator attribute.

## Open questions

1. Which client-side code parses this element and whether it requires the attribute order or the error child position. Resolve against lib-jitsi-meet when the client-facing fixtures are cut; currently unverified (client repos are outside reference/). resolved: the client parses jibri-recording-status by DOM getElementsByTagName and getAttribute by name (lib-jitsi-meet:modules/recording/recordingXMLUtils.ts:28-37) — attribute order and child position are irrelevant to the reader
