# Transcriber — deep notes (sidecar of Transcriber.md)

## 1. Full lifecycle walk

1. Construction. `TranscriptionGatewaySession` builds `new Transcriber(service, context, logger)` after the session's own setup (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java:141-149). The constructor wires `this.transcript` as the first `TranscriptionListener` (jigasi:.../Transcriber.java:214), reads `filterSilence` (215), and builds the `TranslationManager`, adding it as a listener only when translation is enabled (217-221). A second constructor with null room name/url exists for tests (234-237).
2. Session wiring. The session adds itself as `TranscriptionListener` and `TranslationResultListener` when the JVB call is invited, sets room url, and registers every `TranscriptionEventListener` among the publishers plus itself (jigasi:.../TranscriptionGatewaySession.java:159-173, 227-231).
3. Media device. `onConferenceCallInvited` installs a `MediaAwareCallConference` whose audio default device is `transcriber.getMediaDevice()` (jigasi:.../TranscriptionGatewaySession.java:175-190). That call is what makes the JVB leg's receive streams feed the mixer and hence `bufferReceived`.
4. Start. `transcriber.start()` runs right after the JVB call accept path begins (jigasi:.../TranscriptionGatewaySession.java:234). Only afterwards does `addInitialMembers()` walk existing members (236).
5. Membership. Join path: `updateParticipant(id, chatMember)` then `participantJoined(id)` (jigasi:.../TranscriptionGatewaySession.java:326-329). Leave path is delayed 3 s through `leaveThreadPool` so pending final results arrive (jigasi:.../TranscriptionGatewaySession.java:342-360; delay constant `PRESENCE_UPDATE_WAIT_UNTIL_LEAVE_DURATION` = 3000 ms at TranscriptionGatewaySession.java:74). The focus and the transcriber's own resource are excluded (jigasi:.../TranscriptionGatewaySession.java:331-334, 344-346).
6. SSRC binding. `notifyConferenceMemberJoined` calls `updateParticipant(id, conferenceMember)` (jigasi:.../TranscriptionGatewaySession.java:448-452); `Participant.setConfMember` stores it and `getSSRC()` masks the audio SSRC to unsigned (jigasi:.../transcription/Participant.java:415-422, 756-761).
7. Mute flush. On member presence update the session parses the `SourceInfo` JSON element; a muted audio source (`a0` key) triggers `flushParticipantAudioBuffer` (jigasi:.../TranscriptionGatewaySession.java:371-399). This is the mute-management hook: muting flushes partial audio so the last words reach the service.
8. Stop gating. `maybeStopTranscription` schedules a re-check 3 s out: when nobody requests transcription and no leaves are pending, the whole `jvbConference` stops (jigasi:.../TranscriptionGatewaySession.java:415-443). Backend transcribing and visitor counts override (410-414, 797-810).
9. Shutdown. `onJvbConferenceWillStop` calls `willStop()` first, then the session stop path calls `transcriber.stop(null)` and publishes every promise's `publish(transcriber.getTranscript())` (jigasi:.../TranscriptionGatewaySession.java:289-299).

## 2. Event flow (who hears what)

- `TranscriptionResult`: participant session -> `Participant.notify` (sets itself on the result) -> `Transcriber.notify` -> every `TranscriptionListener` (Transcript stores finals; session forwards to publishers) (jigasi:.../transcription/Participant.java:573-580, jigasi:.../Transcriber.java:852-858).
- `TranscriptEvent`: `Transcriber.fireTranscribeEvent` -> `TranscriptionEventListener`s. The session maps START/WILL_END to `TranscriptionStatusExtension` ON/OFF presence and forwards others to publishers such as `RemotePublisherTranscriptionHandler` (jigasi:.../Transcriber.java:904-910, jigasi:.../TranscriptionGatewaySession.java:755-776).
- `TranslationResult`: `TranslationManager` -> `TranslationResultListener`s registered through `addTranslationListener` (jigasi:.../Transcriber.java:639-642).

## 3. Translation wiring detail

`configureTranslationManager` instantiates the class named by `org.jitsi.jigasi.transcription.translationService` reflectively; any failure logs and falls back to `GoogleCloudTranslationService` (jigasi:.../Transcriber.java:243-270). The manager counts how many participants request each target language; `updateParticipantTargetLanguage` moves one count on every presence change (jigasi:.../Transcriber.java:422-435). Visitors add extra languages through `TranscriptionGatewaySession.updateTranslateLanguages` (jigasi:.../TranscriptionGatewaySession.java:813-820).

## 4. Concurrency inventory (for the port)

- `participants` monitor: taken by `maybeAddParticipant`, `getParticipant`, `findParticipant`, `getParticipants`, `checkIfFinishedUp` (jigasi:.../Transcriber.java:308-315, 751-757, 729-743, 775-784, 801-817).
- `executorService`: single thread, created in `start()`, `shutdown()` in `stop()`; pending tasks still run (jigasi:.../Transcriber.java:158-166, 499, 526).
- Unsynchronized listener lists: mutation from any thread, iteration during fan-out; a listener added mid-session races with `notify` (jigasi:.../Transcriber.java:143-150, 628-653).
- `state` field: plain field, no synchronization; transitions happen on whichever thread calls `start`/`stop`/`checkIfFinishedUp` (jigasi:.../Transcriber.java:109, 498, 525, 822).
