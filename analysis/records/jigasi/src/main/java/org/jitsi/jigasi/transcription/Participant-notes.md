# Participant — deep notes (sidecar of Participant.md)

## 1. Audio path, frame by frame

1. Entry. The mixer thread calls `Transcriber.bufferReceived(stream, buffer)`; the transcriber matches the stream SSRC to a participant and calls `p.giveBuffer(buffer)` when the participant has a valid source language (jigasi:.../transcription/Transcriber.java:691-720). The javadoc warns this thread has 20 ms per frame (jigasi:.../transcription/Participant.java:545-553).
2. Handoff. `giveBuffer` stores the `AudioFormat` once, extracts `byte[] data` from the `javax.media.Buffer`, and enqueues `buffer(audio)` on `Transcriber.executorService` (jigasi:.../transcription/Participant.java:554-571). `USE_LOCAL_BUFFER` is hardcoded true, so `sendRequest` from `giveBuffer` is dead in practice (jigasi:.../transcription/Participant.java:71).
3. On the worker. `buffer(audio)`: with a filter, the segment goes to `silenceFilter.giveSegment`; if `shouldFilter()`, drop; else if `newSpeech()` (rising edge), clear the local buffer and use `silenceFilter.getSpeechWindow()` (the merged 200 ms window) as the chunk; otherwise use the raw frame (jigasi:.../transcription/Participant.java:613-641).
4. Accumulate. `buffer.put(toBuffer)`; `BufferOverflowException` or `ReadOnlyBufferException` triggers `sendRequest(audio)` with only the current frame (jigasi:.../transcription/Participant.java:643-650). When remaining space drops under 1920 bytes, send the whole buffer array and clear (651-658). 25 frames means a flush every 500 ms per speaker.
5. Send. `sendRequest` looks up the session by language key. Live session: `session.sendRequest(new TranscriptionRequest(audio, audioFormat, sourceLanguageLocale))` plus stats. Dead session with stream support: silently re-initialize (audio dropped for that tick). No stream support: `sendSingleRequest(request, this::notify)` (jigasi:.../transcription/Participant.java:698-738). The upstream FIXME at 724-731 admits the single-request path cuts sentences mid-word.
6. Ordering guarantee. All worker tasks run on one single-thread executor, so per-participant order is preserved across participants (comment at jigasi:.../transcription/Participant.java:615-616).

## 2. Session lifecycle per language key

- `joined()`: only when called by the transcriber after `updateParticipant`. Reuses `sessions.get(languageKey)` when the session exists and is not `ended()`; otherwise `initStreamingSession(this)` and `addTranscriptionListener(this)` (jigasi:.../transcription/Participant.java:508-526). `isCompleted` resets to false on a new session (524).
- `left()`: ends the current language-key session (jigasi:.../transcription/Participant.java:532-539).
- Completion handshake: session completion -> `Participant.completed()` -> `isCompleted = true` -> `transcriber.checkIfFinishedUp()`; this is what lets the transcriber reach FINISHED during drain (jigasi:.../transcription/Participant.java:582-587, jigasi:.../transcription/Transcriber.java:801-828).
- Failure propagation: any session failure marks the participant complete and stops the entire transcriber with that reason, so one broken speaker stream tears down the session (jigasi:.../transcription/Participant.java:589-595).

## 3. Identity resolution (what lands in transcripts)

- Identifier: constructor argument; the session derives it from the MUC member name / JID resource (jigasi:.../transcription/Participant.java:167-173, jigasi:.../TranscriptionGatewaySession.java:324-329). The focus resource is excluded upstream (jigasi:.../TranscriptionGatewaySession.java:331-334).
- Name: display name, else `"Fellow Jitser"` (jigasi:.../transcription/Participant.java:212-226).
- Email and identity fields (username, userId, groupId) all require `ChatRoomMemberJabberImpl` and its last presence `IdentityPacketExtension` (jigasi:.../transcription/Participant.java:232-244, 305-376).
- Language routing key: `getSourceLanguage()` when `service.supportsLanguageRouting()` else `"global"` (jigasi:.../transcription/Participant.java:348-355). Default source locale is `en-US` (jigasi:.../transcription/Participant.java:144).
- Stats: sent-milliseconds accumulate per service name; Whisper and Oracle assume 16 kHz mono, so the byte divider is 640 not 1920 (jigasi:.../transcription/Participant.java:662-689).

## 4. Port hazards

- Fact: `isRequestingTranscription` throws for non-jabber members; the upstream FIXME says so (jigasi:.../transcription/Participant.java:786-794). The port must return false instead.
- Fact: the overflow branch drops buffered audio (jigasi:.../transcription/Participant.java:647-650). Flagged in the record's Rust design; fixture must document the chosen fixed behavior.
- Fact: `hasValidSourceLanguage` gates all audio into the service; a participant with no presence language is created but silent until a language arrives (jigasi:.../transcription/Participant.java:769-774, jigasi:.../transcription/Transcriber.java:708-714). Transcription stays off for such speakers; stock-client behavior depends on the client sending `transcription-language` presence.
