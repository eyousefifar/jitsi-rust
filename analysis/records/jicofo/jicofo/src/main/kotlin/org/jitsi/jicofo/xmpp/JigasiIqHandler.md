---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt
lang: kt
loc: 272
kind: source
priority: 1
target: focus
subsystem: control.iq
status: done
decision: port
risk: high
requirements: [R-fc-006, R-fc-003]
touchpoints: ["Rayo `dial`/`ref`/`hangup`"]
rust_crates: [tokio, tracing, metrics]
perf_items: 2
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/jigasi/JigasiIqHandlerTest.kt"
fixtures_needed: ["rayo-dial/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/jigasi/JigasiIqHandlerTest.kt]]"
---
## Purpose

`JigasiIqHandler` serves Rayo `dial` IQs from participants: it validates and authorizes the request, picks a Jigasi instance, forwards the dial to that instance, and relays the outcome back to the requester with retry (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt:40-58).

## In the system

`XmppServices` constructs it over client, service, and all visitor connections, only when a jigasi detector exists (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:94-104). Registration/dispatch machinery is [jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt]. The conference side gates with `acceptJigasiRequest` (moderator check, JitsiMeetConferenceImpl.java:2601-2608). Wire shape: docs/04-protocol-reference.md "Rayo `dial`/`ref`/`hangup`".

## Behavior notes

1. Validation order: `from` must parse as a conference bare JID (`bad_request`), the conference must exist by room JID or by visitor-room JID membership (`item_not_found`), and the requester must pass `acceptJigasiRequest` (`forbidden`) (jicofo:.../JigasiIqHandler.kt:58-78).
2. A `JvbRoomName` header, when present, must match the conference room name, else `forbidden` (jicofo:.../JigasiIqHandler.kt:80-89).
3. The handler answers nothing synchronously (`AcceptedWithNoResponse`); the actual dial runs on the IO pool and sends the response itself (jicofo:.../JigasiIqHandler.kt:94-105).
4. Transcriber dial (`destination == "jitsi_meet_transcribe"`) is rejected `not_allowed` when the room is configured for async transcription, and `conflict` when a transcriber member already exists (jicofo:.../JigasiIqHandler.kt:117-139). The error for the conflict case is built but a bug means it is never sent (jicofo:.../JigasiIqHandler.kt:134-138: no `tryToSendStanza`).
5. Instance selection excludes failed instances across retries and uses the conference's bridge regions as preferred regions (jicofo:.../JigasiIqHandler.kt:146, 183-187). No instance gives `service_unavailable` (jicofo:.../JigasiIqHandler.kt:147-155).
6. The forwarded dial gets a fresh stanza id and no `from`; the jigasi response is rewritten as the reply to the original requester (same stanza id) (jicofo:.../JigasiIqHandler.kt:160-164, 204-212).
7. Retry policy: up to 2 retries, excluding timed-out or erroring instances. Exhausted retries answer `remote_server_timeout` (all timed out) or `undefined_condition` (an error response) (jicofo:.../JigasiIqHandler.kt:183-199). `NotConnectedException` aborts silently with a metric (jicofo:.../JigasiIqHandler.kt:165-171).
8. Metrics: rejected/accepted counters, retries, per-instance errors and timeouts, plus three failure-count gauges in the Stats class (jicofo:.../JigasiIqHandler.kt:219-268). XmppServices exposes `statsJson` (jicofo:.../XmppServices.kt:105-106).

## Rust design

Handle in the focus IQ router as an async task: validate synchronously (facts 1-2), then `tokio::spawn` the dial (fact 3) so the sync reply path stays free. The dial is `send_iq(jigasi_jid, DialIq)` awaiting a `oneshot` response with the Smack-equivalent 15 s reply timeout (Smack.kt:64-65). Retry loop is a plain recursive async call with an exclude set (fact 7). Port the forwarded-response rewrite exactly (fact 6). Fix the fact 4 bug deliberately or keep it: keep it as a documented deviation decision — recommend fixing it and noting the difference in the port log, because the current behavior leaves the requester's IQ unanswered. Metrics via the `metrics` crate, names kept identical (fact 8).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the blocking `sendIqAndGetResponse` on the IO pool with an awaited `oneshot` | No pooled thread parked per in-flight dial; 15 s timeouts do not pin threads | low | Checklist item 3: dial storms (many participants requesting SIP at once) park one thread per dial today |
| Skip full `toXML()` in info logs unless debug is enabled (facts 1, 3, 7 log full XML on several paths) | Removes XML serialization per request | low | Checklist item 1: serialization is pure log cost on the request path |

## Tests and fixtures

Port `JigasiIqHandlerTest.kt` (validation errors, visitor-room lookup, transcriber gating, retry and final-error mapping). Fixtures (`rayo-dial/`): a dial IQ, the forwarded dial to jigasi, a jigasi result/error, and each terminal error condition. Risk high; fixtures are the review gate.

## Open questions

1. The fact 4 unsent `conflict` error: confirm no client depends on the missing response. Resolve by testing stock lib-jitsi-meet transcribe flow. Unverified. resolved: static grep of lib-jitsi-meet finds no dependence on the missing conflict response (no jibri/transcribe error-specific handling); docs/12-upstream-defect-ledger.md carries the defect and the port stance (send the error); the M2 transcribe replay confirms
2. `conference.bridgeRegions` contents (per-conference region set) need the JitsiMeetConferenceImpl-notes detail; confirm when porting region preference. resolved: the JitsiMeetConferenceImpl-notes record documents bridgeRegions contents (corpus complete)
