---
id: lib-jitsi-meet:modules/xmpp/ResumeTask.ts
repo: lib-jitsi-meet
path: modules/xmpp/ResumeTask.ts
lang: ts
loc: 189
kind: source
priority: 0
target: client
subsystem: client.connectivity
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["XEP-0198 stream management", "previd resume token"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/NetworkInfo.ts]]"
  - "[[lib-jitsi-meet:modules/util/Retry.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.stream-management.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ResumeTask.spec.ts]]"
---
## Purpose

Schedules and executes the XEP-0198 stream resumption attempt after an XMPP connection drop. It couples the retry backoff to network-online events and rewrites the `previd` resume token into the WebSocket service URL before resuming (lib-jitsi-meet:modules/xmpp/ResumeTask.ts:17-22).

## In the system

`XmppConnection` owns one instance (lib-jitsi-meet:modules/xmpp/XmppConnection.ts:215) and calls `schedule()` on connection drop, `resumeConnection()` on an early reconnect trigger, `cancelResume()` when a new session starts, and `cancel()` on disconnect or give-up (XmppConnection.ts:448, 503, 855-912). The retry count feeds the `MAX_CONNECTION_RETRIES` decision (XmppConnection.ts:862-865). The resume itself is strophe stream-management plugin work (`strophe.stream-management.ts`).

## Behavior notes

1. `schedule()` cancels any pending resume, increments the retry counter, and subscribes a cancellable NetworkInfo listener; the timer is armed only while online, and going offline cancels a pending resume (ResumeTask.ts:170-188).
2. Backoff is full jitter: `getJitterDelay(retry, retry * 1500, 3)` gives 1.5-3 s, 3-9 s, then 4.5-27 s from the third try on (ResumeTask.ts:81-93).
3. `_scheduleResume` is re-entrant safe: a pending timeout makes it a no-op (ResumeTask.ts:75-79).
4. `resumeConnection` is a no-op without a resume token (things may have changed since scheduling) (ResumeTask.ts:115-126).
5. The service URL is rewritten: an existing `previd` query value is replaced only when it differs from the current token; otherwise `previd` is appended (ResumeTask.ts:128-144). Then `streamManagement.resume()` runs inside try/catch, and a throw is logged, not propagated (ResumeTask.ts:146-150).
6. `cancel()` clears the timer, removes the network listener, and resets the retry counter (ResumeTask.ts:159-163).

## Rust design

No port. The port-relevant contract is server-side: our XMPP server must honor XEP-0198 resumption with a `previd` carried in the WebSocket URL query for websocket reconnects (fact 5), with the client-driven retry ladder of fact 2 as the expected load shape after a server restart (docs/09-rustdesk-transport-lessons.md#3 reconnect-with-jitter pattern). For a Rust test client: `ResumeTask { retries: u32, timer: Option<Delay>, online: watch::Receiver<bool> }` driving `xmpp-core` resume.

## Performance opportunities

None applies. One timer and one listener per drop; no per-message cost (docs/10-performance-playbook.md#5). The 1.5-27 s jitter ladder is itself the thundering-herd protection; do not shorten it server-dependently.

## Tests and fixtures

Port the behavior shape of `ResumeTask.spec.ts` (exists upstream, lib-jitsi-meet:modules/xmpp/ResumeTask.spec.ts) into the future Rust client test suite if one is built; for the server port, the acceptance check is an integration test: drop the socket, reconnect with `previd`, assert the stream resumes with unacked stanzas replayed. Fixture: none beyond a captured resume sequence in the XMPP fixture set (unverified existing coverage).

## Open questions

none.
