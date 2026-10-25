---
id: jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java
lang: java
loc: 818
kind: source
priority: 1
target: sip
subsystem: sip.callcontrol
status: done
decision: port
risk: high
requirements: [R-fc-006, R-fc-001, R-fc-002]
touchpoints: ["Rayo `dial`/`ref`/`hangup`", "ColibriStatsExtension (brewery presence)"]
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["rayo-dial/", "muc-presence/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlAuthorizationException.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/GatewayListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/RegisterThread.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HangUp.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua]]"
---
## Purpose

`CallControlMucActivator` is jigasi's brewery-mode call control. Every jigasi XMPP account with a `BREWERY` room property joins that MUC, advertises the jigasi disco feature, and publishes stats presence so the focus can find and load-balance instances. It registers Rayo `dial`/`hangup` IQ handlers on each connection and runs the dial-to-session flow, including the MUC-join wait and the response URI rewrite (CallControlMucActivator.java:46-55). Deep walkthrough: [CallControlMucActivator-notes.md](CallControlMucActivator-notes.md).

## In the system

`Main` starts it as an activator (Main.java:338). It owns the single `CallControl` instance (120-131) and binds gateways lazily through the OSGi service listener (174-216). The REST admin API mutates its brewery accounts (`HandlerImpl.java:398-460`). The focus side that consumes this endpoint is the `JigasiIqHandler` dial relay (jicofo record, facts 5-7); this file is its wire counterpart. `Statistics` writes the presence it advertises (Statistics.java:830-890).

## Behavior notes

1. Provider discovery: only XMPP providers whose account carries the `BREWERY` room property are initialized; each gets a registration listener and a `RegisterThread` (CallControlMucActivator.java:222-244).
2. Registration transitions run on the shared `jigasi-callcontrol` pool (86, 253-278): REGISTERED joins the brewery room, UNREGISTERING leaves it.
3. `joinCommonRoom` registers the dial and hangup IQ handlers on the raw connection, joins the room as the connection resource (or default nick), logs the BOSH session id, and pushes initial stats presence so the focus recognizes a real jigasi (284-342, presence writer at Statistics.java:815-820).
4. Joining also adds the `http://jitsi.org/protocol/jigasi` disco feature to make sure the caps version is initialized (307-308, feature constant in Util.java:63).
5. Late gateway binding: a `SipGateway` or `TranscriptionGateway` service appearing later is added as listener and set on `CallControl` (174-216).
6. Dial IQ handling returns null (no sync reply) and defers to the pool; a `RejectedExecutionException` answers `internal_server_error` inline (589-624).
7. Dial processing calls `CallControl.handleDialIq`; authorization failures map to the `forbidden` error IQ, other exceptions to `internal_server_error` with the message (626-654).
8. Before replying, `setDialResponseAndRegisterHangUpHandler` waits up to the configured MUC-join timeout for the session to join its room (`WaitToJoinRoom` latch, fired by room join, lobby review, or conference-not-live; 670-710, 716-772).
9. The `RefIq` URI is rewritten from the call resource to `xmpp:<room identifier>/<nickname>` so later hangups reach the participant, and a `HangUpIqHandler` is registered on that room's connection (700-705). A null room (meeting not live and no lobby) skips the rewrite and only logs (697-709).
10. The hangup handler looks the session up by the context call resource and hangs it up with no null check; a stale hangup NPEs (783-788). Unverified: how Smack surfaces the exception to the requester. — blocker: needs live observation or the referenced external source
11. `RayoIqHandler` builds each `CallContext` from the account properties `DOMAIN_BASE`, `BOSH_URL_PATTERN`, and `MUC_DOMAIN_PREFIX` (802-814; property names at CallContext.java:72-83).
12. Brewery account CRUD is exposed statically for REST: `addCallControlMucAccount` (same-uid dedupe, forced reconnect flag, `loadAccount`), `removeCallControlMucAccount`, and `listCallControlMucAccounts` scanning config properties ending in `BREWERY` (428-543).
13. `stop` unregisters every jabber provider (139-162).
14. Session lifecycle events (add, remove, JVB room joined) re-publish stats presence (377-419); the presence itself carries conferences, participants, shutdown, stress, region, and version stats (Statistics.java:858-884).

## Rust design

The brewery becomes one MUC client task per account on the shared `focus`-style client stack (R-fc-001, R-fc-002), each owning its room state and stats-presence publishing. A single call-control actor replaces `CallControl` wiring plus the thread pool (facts 2, 6): dial IQs arrive as messages, dial processing is a spawned task whose completion sends the reply through the owning connection (fact 6), and the join wait becomes an awaited signal from the session's state machine with the same timeout (fact 8) instead of a `CountDownLatch` on a pooled thread. Keep the wire contract exact: handler registration per connection (fact 3), the `xmpp:<room>/<nick>` URI rewrite (fact 9), the `forbidden`/`internal_server_error` mapping (fact 7), and the initial stats push timing (fact 3). Account CRUD (fact 12) maps to config-file edits plus restarts of the per-account task. Fix the fact 10 missing null check as a deliberate deviation: reply with `item_not_found` and log it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the grow-to-1000-thread pool with the actor's spawned tasks | No thread explosion under dial storms; bounded queues shape backpressure | low | Checklist item 3: every dial parks a pooled thread for the whole MUC-join wait, up to the join timeout (facts 6, 8); a storm parks one thread per call. |
| Debounce stats-presence republishing per account | One presence per change window instead of one per session event | medium | Checklist item 3/5: every session add/remove/join fans out a presence to every brewery account (facts 3, 14); at 10x call churn this multiplies into presence storms the focus must re-parse. |

Checklist (docs/10#5): 1. allocations: per-IQ stanza parsing only; fine. 2. copies: none beyond stanza trees. 3. locks: `addCallControlMucAccount` is synchronized (fact 12) and collapses into the account-manager actor. 4. syscalls: none here; IO lives in the XMPP client. 5. at 10x: the thread pool (fact 6) and stats fan-out (fact 14) break first. 6. techniques: docs/09#3.2 async state machine; no packet-path technique applies.

## Tests and fixtures

Port `CallsHandlingTest` (`testOutgoingSipCall`, `testMultipleTime`, jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:170, 240), which exercises dial through the brewery path with `MockJvbConferenceFocus`. Fixtures (risk high gate): `rayo-dial/` (dial IQ to the brewery occupant, rewritten `RefIq`, hangup IQ, error replies) and `muc-presence/` (brewery join presence with jigasi caps feature, stats presence with conferences/participants/version). Port-level tests: join-wait timeout answers after the timeout (fact 8), lobby fallback path (fact 8-9), unauthorized dial (fact 7).

## Open questions

1. The exact brewery join presence sequence (history request, max-stanzas) is sip-communicator behavior, not in `reference/`. Resolve from a captured XMPP trace before freezing `muc-presence/`. blocked: needs live capture or deployment survey — not statically answerable
2. Fact 10: confirm what a stock focus sees when the hangup target vanished, to pick the right error condition for the deliberate null-check fix. Resolve by replaying the `JigasiIqHandler` hangup path against a stock focus. blocked: replaying the `jigasiiqhandler` hangup path against a stock focus — not answerable statically in this pass
3. Whether the focus requires the initial stats presence to arrive before considering the instance selectable (fact 3) or whether the disco feature alone suffices. Resolve in `crates/focus` when porting `JigasiDetector`. blocked: not answerable from the corpus; needs port-time verification

## 