---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingParamsPacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingParamsPacketExt.java
lang: java
loc: 137
kind: source
priority: 1
target: protocol
subsystem: protocol.jibri
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["recording-params@http://jitsi.org/protocol/jibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/jibri/JibriIqProviderTest.java"]
fixtures_needed: ["jibri/start-recording-params.xml", "jibri/start-recording-params-empty.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
---
## Purpose

A child of a start request describing a non-default recording: `<recording-params xmlns='http://jitsi.org/protocol/jibri' tile-resolution='1280x720' tile-count='2' max-full-resolution-participants='3'/>` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingParamsPacketExt.java:23-41). The class doc fixes the contract: parameters say what the recording must look like, never how; every parameter is optional; an absent extension means the default recording; jibri refuses what it cannot serve while still idle (lines 23-41).

## In the system

Producer: jicofo `JibriSession.addRecordingParams` copies the room's configured params into a start IQ and omits the element when every attribute would be absent (jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java:511-537). Consumer: jibri `XmppApi.recordingParams()` reads all three values as raw strings and defers validation to `RecordingProfiles.resolve` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:506-522). Parsed as a child extension of the jibri IQ by [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java]] fact 5.

## Behavior notes

1. Element `recording-params`, jibri namespace, plus a static `QNAME` (RecordingParamsPacketExt.java:48-55).
2. Attributes: `tile-resolution` is a free-form `WIDTHxHEIGHT` string (60-63, 86-101); `tile-count` and `max-full-resolution-participants` are integers (65-70, 103-136). All optional; getters return null when absent (90-93, 108-113, 126-131).
3. Integer getters throw `NumberFormatException` on a present but non-numeric value; the javadoc says the caller is expected to refuse the request, because the sender asked for something unservable (103-107, 120-125).
4. The jibri consumer deliberately bypasses the throwing getters and reads `getAttributeAsString` for all three (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:509-521), so a malformed number reaches `RecordingProfiles.resolve` as a string and is refused there in one counted place (jibri XmppApi fact 13).
5. The jicofo producer skips the element entirely when all params are absent, so the wire never carries an empty element (jicofo:.../JibriSession.java:524-530). The class doc's example shows the full shape (RecordingParamsPacketExt.java:34-41).

## Rust design

In `crates/protocol::jibri`: `struct RecordingParams { tile_resolution: Option<String>, tile_count: Option<String>, max_full_resolution_participants: Option<String> }`. Keep the values as strings in the protocol crate (fact 4: the authoritative validation is jibri-side and format-aware); parse `WIDTHxHEIGHT` and integers only in the `recorder` crate where refusal is decided and counted. Helper `is_empty()` mirroring the jicofo producer check (fact 5) so the focus port can omit a nothing-to-say element. Unknown attributes or children ignored (R-pr-003).

## Performance opportunities

None applies. Three optional attributes on a start IQ, one per recording start (docs/10-performance-playbook.md#5 items 1-5 trivially bounded).

## Tests and fixtures

The upstream `JibriIqProviderTest.java` (worklist item) parses the nested element through the IQ provider; port it. Fixtures: `jibri/start-recording-params.xml` — start IQ with the full three-attribute child (fact 5 shape), round-trip per R-pr-002; `jibri/start-recording-params-empty.xml` — a request with no child element that must parse with `None` (absence means default recording, class doc). Risk:medium gate: the string-typed design must be pinned by a test that a non-numeric `tile-count` parses at the protocol layer and is rejected at the recorder layer (facts 3-4).

## Open questions

1. The exact refusal path and error shape jibri uses for an unservable parameter value (`BadRequestPacketExt` detail wording) lives in `RecordingProfiles.resolve`, outside this repo clone. Resolve when writing the `recorder` crate's params module; currently unverified here. resolved: RecordingParams.kt is in the clone after all: RecordingProfiles.resolve throws BadRequestException for out-of-range maxFullResolutionParticipants (:101-108), tileResolution/tileCount mismatch (:113-115), tile layouts with xrandr disabled (:116-118) — jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt:91-121
