# JibriSession-notes

Companion to [JibriSession.md](JibriSession.md). Cites `jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java` as J:lines.

## 1. Full status/retry walk

States held in two fields: `jibriStatus` (UNDEFINED, PENDING, ON, OFF) and `currentJibriJid` (J:69, 97). The session is "pending" while UNDEFINED or PENDING (J:285-288) and "active" only at ON (J:276-279).

Start path, in call order:

1. `start()` (J:295-313): synchronized. Any exception bumps `JibriStats.sessionFailed(type)`; `NotAvailable`/`AllBusy` additionally bump `noInstanceFailed`. Both metrics then re-fire from the owner's error mapping (BaseJibri publishes failure to the client IQ).
2. `startInternal()` (J:320-364):
   - `jibriDetector.selectJibri()` returns null: `AllBusy` when `isAnyInstanceConnected`, else `NotAvailable` (J:325-335). The distinction is user-visible: "all recorders busy" vs "recording currently unavailable".
   - `sendJibriStartIq` throws `NotRetryable`: state cleared (`currentJibriJid = null`, pending timeout cancelled) and the error propagates with no retry (J:343-350).
   - Other exceptions: `jibriDetector.instanceFailed(jibriJid)` penalizes the instance in selection, then retry if under `maxNumRetries`, else `InternalServerError` (J:351-363).
3. `sendJibriStartIq(jibriJid)` (J:537-675):
   - Sets `currentJibriJid` before sending (J:542) — this is what makes `accept()` (J:442-445) admit the response.
   - IQ field map: action START; session-id; app-data (raw JSON string); stream-id + recording-mode STREAM + optional youtube-broadcast-id, or recording-mode FILE; sip-address; display-name; rtcstats-enabled; room; `supports-bad-request=true` (J:550-582). The flag changes the jibri contract: without it a synchronous refusal must be reported asynchronously, and a focus that does not understand it retries the doomed request elsewhere (J:575-578 comment).
   - Recording params extension: only attributes the room actually set are written; if none, the extension is omitted entirely so jibri applies its defaults (J:511-531).
   - `reschedulePendingTimeout()` runs before the send, so every retry leg restarts the window (J:595-598).
   - Blocking `sendIqAndGetResponse` (J:600). Timeout -> fire-and-forget STOP to the same jibri, then `UnexpectedResponse` (J:602-638). The STOP matters: the jibri may still be starting chrome, and without the stop it would join the conference later and hang there.
   - Response classification order (J:639-674): non-JibriIq -> UnexpectedResponse; OFF + failure + BUSY -> `OneBusy`; `bad-request` extension -> `NotRetryable(detail)`; OFF + failure + should-retry=false -> `NotRetryable`; status != PENDING -> UnexpectedResponse; PENDING -> falls into `processJibriIqFromJibri`, which stores status and dispatches to the owner.

Retry counter: `numRetries` is per session, not per leg; `retryRequestWithAnotherJibri` increments then re-enters `start()` (J:729-734). With `maxNumRetries < 0` the budget is infinite (J:720-723: the check requires `maxNumRetries >= 0`).

## 2. Status update decision table

`handleJibriStatusUpdate(from, newStatus, failureReason, shouldRetry)` (J:750-844). Entries in evaluation order:

| Condition | Action |
|---|---|
| `currentJibriJid == null` (stopped/cleaned) | ignore, log "already cleaned up" (J:761-765) |
| `from != currentJibriJid` | ignore (J:766-771) |
| leaving PENDING (any new status) | cancel pending timeout (J:772-777) |
| failureReason != null, shouldRetry null | treat as no-retry, warn (J:783-792) |
| failure + shouldRetry + budget left | `retryRequestWithAnotherJibri()`; success keeps session; failure dispatches (newStatus, failureReason) + cleanup (J:794-812) |
| failure, no retry / no budget | dispatch (newStatus, failureReason) + cleanup (J:814-829) |
| clean OFF | dispatch (OFF, null) + cleanup (J:831-838) |
| ON | dispatch (ON, null), session stays (J:839-843) |
| PENDING | dispatch only (falls through all branches; owner sees PENDING) |

Every dispatch with a failure reason also counts `session_failed` (J:244-251).

Synthetic failure injections that reuse the table:

- Pending timeout while PENDING: `stop(null)` (no terminator) then OFF + ERROR + retry=true (J:873-897). The stop-before-retry ordering prevents the old instance from joining the conference while a new one starts.
- Detector `instanceOffline(currentJibriJid)`: OFF + ERROR + retry=true (J:1010-1023). The handler is registered per session at construction (J:233) and removed on stop/cleanup (J:385, 434).

## 3. Stop semantics

`stop(initiator)` (J:373-427) is deliberately one-way: no response is read. Order: record terminator -> remove detector handler (offline events can no longer trigger retries) -> cancel pending timeout -> send STOP (with TraceParent) -> dispatch OFF -> null `currentJibriJid`, reset `numRetries`. The immediate dispatch is what publishes `off` to the MUC for user-initiated stops; for conference shutdown the owner nulls its reference first, making the dispatch a no-op (J:420-422 comment).

In-flight callbacks after cleanup are neutralized twice: the `accept()` JID filter (J:442-445) and the `currentJibriJid == null` guard (J:761-765).

## 4. Concurrency debt to not replicate

- `currentJibriJid` is marked inconsistent-sync by FindBugs with an upstream TODO (J:66-69): written under `synchronized` in some paths, read unguarded in `accept`/handler paths.
- The retry ladder re-enters the synchronized `start()` recursively (J:729-734 -> J:295), so a retry holds the session monitor across another blocking IQ round trip.
- The pending timeout task runs on the shared scheduled pool and re-synchronizes on the session (J:877-895).

The Rust design in the main record (one message-driven task per session) removes all three; the observable contract is the table in section 2 plus the dispatch order, not the locking.

## 5. Wire checklist for fixtures

Every attribute/child below is asserted by clients or the jibri side (XmppApi record) and must round-trip:

1. START: `action=start`, `session_id`, `room`, `recording_mode` (STREAM/FILE), `stream_id`, `youtube_broadcast_id`, `sip_address`, `display_name`, `rtcstats_enabled`, `supports_bad_request` (J:550-582), `app_data` child, `recording-params` child with only set attributes (J:511-531), `traceparent` child (J:584-594).
2. PENDING result: `status=pending`.
3. BUSY result: `status=off`, `failure_reason=busy`.
4. Refusal result: `bad-request` extension with `detail` (J:652-659).
5. Async failure IQ: `status=off`, `failure_reason`, `should_retry` (J:779-792).
6. STOP: `action=stop`, `session_id` (J:391-395, 609-614).
