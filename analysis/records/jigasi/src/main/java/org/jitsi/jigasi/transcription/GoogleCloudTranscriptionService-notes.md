# GoogleCloudTranscriptionService — notes sidecar

Sidecar for [GoogleCloudTranscriptionService.md](GoogleCloudTranscriptionService.md). All cites are `jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java` unless marked.

## 1. Streaming session state machine (port as `enum SttStreamState`)

States and transitions, from the manager and observer code:

- `Idle` — no stream. Entry: service constructed (443-445) or previous stream terminated. Exit: first `sentRequest` opens a stream (747-754).
- `Streaming` — one bidi stream open; `currentRequestObserver` non-null (745-765). Each send: cost check (740-743), then config-first framing handled inside `createObserver` (702-707), then audio-only requests.
- `Chaining` — cost interval reached: `terminateCurrentSession` closes the stream via `onCompleted` (804-817), cost totals flush (581-594), next send opens a new stream with a new observer UUID and timestamp (864-898, 747-754).
- `IdleTimedOut` — 2 s without sends: `TerminatingSessionThread` fires `terminateCurrentSession` (1115-1131). Any send interrupts the timer first (764); the timer re-arms by recursion (1123-1129).
- `Stopped` — manager `stop()` (795-799) or `ResourceExhausted` (1026-1034). Sends are refused with a warning (726-731). Terminal for the session.

Error-message responses (905-919) and empty results (922-930) recycle to `Idle`, not to `Stopped`. Final results recycle to `Idle` after delivery (948-952).

## 2. Upstream quirks to replicate or consciously fix

1. Speech-context no-op: both pipelines in `addSpeechContexts` lack terminal stream operations (390-401), so the action-handler phrase dictionary never reaches the API. Replicating keeps recognition parity; fixing changes API behavior and cost.
2. Recursive timer re-arm: `run()` calls itself in the interrupt catch (1115-1131). One frame per send within a stream window; at 20 ms chunks that is up to ~3000 frames per 60 s window. Harmless in Java, but it is why the Rust timer must be a resettable deadline, not a re-entrant task.
3. `sendSingleRequest` transcripts come from protobuf `toString()` (338-346), so its "transcription" is the message's text rendering, not the utterance. Unused by `Transcriber` (`unverified` for other callers).
4. Response observer objects are per stream but the listener list is per manager (619, 889-898), so listeners survive stream chaining; only the UUID/timestamp stamping changes per stream.
5. `ended()` reports the executor shutdown state (473-476), so a session reports ended even while late responses may still arrive (486-487 comment). Port: `ended` means "no more sends accepted", not "stream closed".

## 3. Cost model summary (for the stats fixtures)

- Chunk duration: `TranscriptionRequest.getDurationInMs` (738; TranscriptionRequest.java:71).
- Interval: 60 000 ms (513). `aboveCostInterval` fires at `summed + chunk >= 60000` (563-566).
- On session end: `intervals = 1 + summed/60000` (integer division, 584), added to `total_transcriber_g_minutes`; per-request count adds to `total_transcriber_g_requests` (571-575). Both reset to zero per stream end (592-593).
