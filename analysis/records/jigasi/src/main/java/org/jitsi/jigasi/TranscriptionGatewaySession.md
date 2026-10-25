---
id: jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java
lang: java
loc: 820
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet", "muc#roominfo_jitsimetadata"]
rust_crates: [tokio, tracing, serde_json]
perf_items: 2
tests_to_port: []
fixtures_needed: ["transcription/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionEventListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResultListener.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionRequestExtension.java]]"
---
## Purpose

`TranscriptionGatewaySession` joins a JVB conference as the invisible "Transcriber" participant and runs the transcription loop: it redirects the JVB call's audio device into the `Transcriber`, tracks who is speaking by MUC member identity, publishes results and translations back to the room, and decides when to leave (TranscriptionGatewaySession.java:42-53, 166-201).

## In the system

`TranscriptionGateway.createOutgoingCall` constructs it with the selected service and the shared `TranscriptHandler` (TranscriptionGateway.java:267-274). The `JvbConference` drives it through the base-class callbacks (see `AbstractGatewaySession` record, facts 4-9). `JvbConference` also feeds it backend-transcribing and visitor-language updates through `setBackendTranscribingEnabled`, `setVisitorsCountRequestingTranscription`, and `updateTranslateLanguages` (786-819). Results flow out through `TranscriptHandler.publishTranscriptionResult` (733-746).

## Behavior notes

1. No SIP leg at all: incoming calls and DTMF throw (TranscriptionGatewaySession.java:522-549), translator mode is unsupported (TranscriptionGatewaySession.java:463-466), resume is unsupported (TranscriptionGatewaySession.java:778-781), setup span ends on `onJvbCallEstablished` (TranscriptionGatewaySession.java:273-280). MUC display name is the constant `Transcriber` (TranscriptionGatewaySession.java:68, TranscriptionGatewaySession.java:749-752).
2. Audio tap: on JVB invite it swaps in a `MediaAwareCallConference` whose default audio device is `transcriber.getMediaDevice()`, so every received audio packet lands in the transcriber's buffer; video keeps the default with an upstream FIXME (TranscriptionGatewaySession.java:177-193).
3. Config gate: if `service.isConfiguredProperly()` is false, it posts "Transcriber is not properly configured..." to the room and stops the conference (TranscriptionGatewaySession.java:212-220).
4. Start sequence in `onConferenceCallStarted`: register publishers as event listeners, `transcriber.start()`, `addInitialMembers()`, collect transcript publish promises, optionally start recording on the transcriber device, send a welcome message, accept the JVB call (TranscriptionGatewaySession.java:222-270).
5. Initial member seeding skips the bridge address `jvb` in conference members, the `focus` chat member, and any chat member without a JID resource (TranscriptionGatewaySession.java:556-623). Participant identity is the MUC resource part: chat member name, or conference member JID resource (TranscriptionGatewaySession.java:666-726).
6. Member lifecycle: join registers and announces `participantJoined` unless focus (TranscriptionGatewaySession.java:317-330); leave schedules `participantLeft` 3 s later on a shared 2-thread pool, counting in-flight leaves (TranscriptionGatewaySession.java:333-360, TranscriptionGatewaySession.java:115-121). The 3 s wait lets trailing transcription results flush (TranscriptionGatewaySession.java:74-75, TranscriptionGatewaySession.java:348).
7. Mute flush: a presence `SourceInfo` extension (`jabber:client`) parsed as JSON, any key ending `a0` with `muted: true`, triggers `flushParticipantAudioBuffer` for that participant (TranscriptionGatewaySession.java:365-397).
8. Leave decision `maybeStopTranscription`: while transcribing with nobody requesting — no requesting participants, `isBackendTranscribingEnabled` false, zero visitors requesting — it re-checks after 3 s and then stops the conference; in-flight leaves defer the stop recursively (TranscriptionGatewaySession.java:413-443). The two setters re-run the check (TranscriptionGatewaySession.java:786-801).
9. Results: `TranscriptionResult` and `TranslationResult` go to `TranscriptHandler` for room publishing (TranscriptionGatewaySession.java:484-499, TranscriptionGatewaySession.java:733-746); a transcription `failed` stops the conference (TranscriptionGatewaySession.java:516-520).
10. Status presence: `TranscriptEvent` START and WILL_END send a `TranscriptionStatusExtension` presence extension with ON or OFF; WILL_END forces OFF even while still transcribing (TranscriptionGatewaySession.java:755-773).
11. Translation languages: `updateTranslateLanguages` diffs the new language list against the old, adding and removing streams on the `TranslationManager` (TranscriptionGatewaySession.java:807-819).
12. Final publish: on conference stop, if the transcriber has not finished, `transcriber.stop(null)` then every collected promise publishes the final `Transcript` (TranscriptionGatewaySession.java:283-304). The upstream FIXME notes this fires only when everyone leaves, never on explicit transcription stop (TranscriptionGatewaySession.java:286-288).

## Rust design

One session actor task; the `Transcriber` (its own record) becomes a separate audio-consuming task that this actor commands. Mapping:

- The audio tap (fact 2) becomes a media-pipeline tap: the JVB leg's received audio stream clones PCM frames into the transcriber's ring buffer before or alongside playout. No device object graph; the tap is a subscriber of the stream task.
- Member tracking (facts 5-6) is a `HashMap<String, ParticipantState>` in the actor; the 3 s delayed leave becomes a `tokio::time::sleep_until` task per leaving participant, cancel-checked at fire time. The shared `leaveThreadPool` and `numberOfScheduledParticipantsLeaving` counter disappear; ordering comes from the actor loop.
- `maybeStopTranscription` (fact 8) collapses into one `LeaveDecision` evaluation on every relevant event plus a 3 s timer reset, replacing the recursive reschedule.
- Wire shapes stay identical: `TranscriptionStatusExtension` presence (fact 10), room messages (facts 3-4), and the publisher formats owned by `TranscriptHandler`. `SourceInfo` mute flush (fact 7) parses the same JSON keys.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Per-participant timer tasks replace the shared 2-thread pool plus counter | No global serialization of leave events across sessions; no lock per event | low | Checklist item 3 and 5: one static pool serves every session (fact 6, 115-116); at 10x conferences leaves queue behind other rooms' leaves |
| Audio tap as ring-buffer subscriber, not device indirection | One bounded-buffer copy per audio frame into the transcriber, no per-packet allocation | medium | Checklist item 1-2: the media device chain is the only per-packet cost in this class (fact 2); the port must keep it copy-bounded and drop-oldest under load |

Checklist (docs/10#5): 1. allocations: JSON parse per presence update with SourceInfo (fact 7), bounded; results per utterance. 2. copies: one audio copy per frame (fact 2), unavoidable for transcription. 3. locks: `synchronized(this)` per leave event (fact 6) and the pool queue, removed by the actor. 4. syscalls: none here; network lives in services and XMPP client. 5. at 10x: the static pool breaks first (fact 6), then per-presence JSON parsing (fact 7). 6. technique: actor plus bounded queue (docs/09#3.2); the audio tap is the one packet-path element.

## Tests and fixtures

No upstream test exercises this session (`CallsHandlingTest` never creates it; no transcription test exists in the tree). `decision: port` reason: behavior is fully specified by the facts above and testable against a fake transcription service. Port-level tests: config-gate leaves with room message (fact 3), focus/jvb/no-resource skips (fact 5), 3 s leave flush ordering (fact 6), mute flush on `a0` (fact 7), stop decision with visitors and backend flags (fact 8), status extension ON/OFF at WILL_END (fact 10). Fixtures: `transcription/` member-join/leave presence with `SourceInfo`, a `TranscriptionStatusExtension` presence sample, and one result message stream.

## Open questions

1. `Transcriber`, `TranscriptHandler`, and the services live in `org.jitsi.jigasi.transcription` and carry the audio buffering, request tracking, and result formatting; their records own those behaviors (`unverified` here). Resolve the tap contract (fact 2) when porting `Transcriber`. blocked: needs live capture or deployment survey — not statically answerable
2. The `muc#roominfo_jitsimetadata` data-form field constant (62) is declared but unused in this file; who sets it is `unverified`. Check the `JvbConference` record before dropping it in the port. blocked: not answerable from the corpus; needs port-time verification
3. Whether `numberOfVisitorsRequestingTranscription` counts per-room or per-visitor-node visitors is `unverified` (set from `JvbConference` at 796-801); confirm against the visitors flow in that record. blocked: not answerable from the corpus; needs port-time verification

## 