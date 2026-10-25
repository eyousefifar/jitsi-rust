---
id: lib-jitsi-meet:modules/xmpp/strophe.jingle.js
repo: lib-jitsi-meet
path: modules/xmpp/strophe.jingle.js
lang: js
loc: 530
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: high
requirements: [R-xs-005, R-cl-002]
touchpoints: ["jingle@urn:xmpp:jingle:1", "session-initiate", "transport-info", "source-add/source-remove", "bridge-session@http://jitsi.org/protocol/focus", "XEP-0215 extdisco (urn:xmpp:extdisco:1|2)"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/jingle-session-initiate.xml", "xmpp/extdisco.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeSessionPacketExtension.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleHelperFunctions.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheErrorHandler.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
---
## Purpose

`JingleConnectionPlugin` is the connection-level Jingle dispatcher. It registers the `urn:xmpp:jingle:1` IQ-set handler, validates sessions, acks every request, routes the eight supported actions to `JingleSessionPC` or XMPP events, and fetches STUN/TURN credentials over XEP-0215 (lib-jitsi-meet:modules/xmpp/strophe.jingle.js:94-123, 371-415).

## In the system

xmpp.ts constructs it once per connection with the shared `iceConfig` (jvb and p2p split) and attaches it via `addConnectionPlugin('jingle', ...)` (lib-jitsi-meet:modules/xmpp/xmpp.ts; XmppConnection.ts:139). Incoming `session-initiate` emits `CALL_INCOMING`, which `JitsiConference.onIncomingCall` consumes to bind the session to the conference (lib-jitsi-meet:JitsiConference.ts:4314-4343). Session state machines live in [lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]; source JSON expansion in [lib-jitsi-meet:modules/xmpp/JingleHelperFunctions.ts].

## Behavior notes

1. Only `iq type='set'` with a `jingle` child in `urn:xmpp:jingle:1` reaches `onJingle` (strophe.jingle.js:121-122). A `result` ack is built first and sent at the end of every path (strophe.jingle.js:136-139, 324).
2. Unknown session on any action but `session-initiate` answers `cancel/item-not-found` plus `unknown-session` (`urn:xmpp:jingle:errors:1`); the same pair answers a JID mismatch, since the local JID is not checked at all (strophe.jingle.js:143-177).
3. A duplicate `session-initiate` sid answers `cancel/service-unavailable` (strophe.jingle.js:178-191).
4. P2P vs JVB is decided by the resource of the `from` JID: resource `'focus'` means JVB, anything else is P2P (strophe.jingle.js:197). This is the heuristic the "focus" MUC nickname convention exists for.
5. `<json-message>` children inside `jingle` are translated to standard Jingle `<source>`/`<ssrc-group>` elements via `expandSourcesFromJson` before the action switch (strophe.jingle.js:201-223).
6. `session-initiate` reads `bridge-session[@xmlns='http://jitsi.org/protocol/focus']/@id`, creates a responder `JingleSessionPC` with a deep clone of the matching ice config, and emits `CALL_INCOMING(sess, jingle, perfNow)` (strophe.jingle.js:226-248).
7. `session-accept` collects `content>description@ssrc` values (P2P peer SSRCs) and emits `CALL_ACCEPTED` (strophe.jingle.js:250-262). `content-modify` delegates to `sess.modifyContents` (strophe.jingle.js:264-267).
8. `transport-info` is logged with candidates rendered as text, omitting `ip` and `rel-addr` from logs (strophe.jingle.js:16, 269-273). A transport tagged with `ice-generation` is treated as a new ICE agent from a bridge in-place ICE restart and applied atomically via `onBridgeIceRestartTransport`, bypassing the generic path (strophe.jingle.js:275-282).
9. `session-terminate` reads the first `<reason>` child's tag as the condition and `<text>` as the message, calls `terminate(sid)` (which invokes `onTerminated` only when state is not `ended` and deletes the session), and emits `CALL_ENDED` (strophe.jingle.js:287-305, 359-366).
10. `transport-replace` is not supported and only logs an error; `source-add`/`source-remove` map to `addRemoteStream`/`removeRemoteStream`; any other action answers `cancel/bad-request` (strophe.jingle.js:306-322).
11. `getStunAndTurnCredentials` sends `services` GET to the XMPP domain in `urn:xmpp:extdisco:2` and falls back to `extdisco:1` on error [R-xs-005] (strophe.jingle.js:385-414).
12. The services reply is parsed either from the pre-parsed `res.services` array (Strophe extdisco plugin) or from XML `<service>` attributes; `stun` yields `stun:host[:port]`, `turn`/`turns` add username/credential and `?transport=` when not udp (strophe.jingle.js:62-89, 423-437).
13. `iceServersOverride` entries can rewrite, add, or delete (`urls: null`) server sets per type (strophe.jingle.js:440-479). The list is then Fisher-Yates shuffled for load balancing (strophe.jingle.js:482-488), and filtered: with `useTurnUdp` the JVB config keeps any `turn*`, otherwise only TURN/TCP; the P2P config keeps everything (strophe.jingle.js:490-500).

## Rust design

No port. Behavior contract for `crates/bridge` and `crates/focus`:

1. Every Jingle IQ-set must be acked, and error conditions must match facts 2-3 and 10 exactly; a stock client treats a missing `unknown-session` as an anomaly and logs a warning path difference only, but the ack timing is load-bearing for ICE (ack before media setup proceeds).
2. The `bridge-session` element with the colibri session id (fact 6) is how the client correlates the Jingle session with the bridge channel; the bridge's `session-initiate` must include it (docs/03-control-plane.md#3 step 13).
3. XEP-0215 credential allocation (`crates/xmpp`, R-xs-005) must answer both extdisco:2 and extdisco:1 shapes, because clients still fall back (fact 11). Credentials are short-lived TURN-rest style (strophe.jingle.js:372-374).
4. The client's TURN/TCP-only filter for the JVB path (fact 13) means the bridge's relay candidates must be reachable over TCP 443 for restricted networks; deployment fact for the `crates/bridge` docs.
5. Rust mirror for the headless test client: a `JingleRouter { sessions: HashMap<String, SessionEvent> }` implementing facts 2-10 with plain event enum, no WebRTC.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): one object lookup per IQ (strophe.jingle.js:141); candidate logging builds strings per transport-info only when debug is on — but the `_parseIceCandidates` array runs unconditionally (strophe.jingle.js:269-273, 28-48).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Skip `_parseIceCandidates` string building unless debug logging is enabled (strophe.jingle.js:28-48, 271-273) | Removes per-transport-info string and array churn during ICE gathering bursts | low | Checklist item 1: dozens of candidates per session become throwaway strings; the data path is untouched. Wire-invisible, client-only (Nitro era) with JS fallback [R-cl-002]. |

## Tests and fixtures

Upstream reference test: `modules/xmpp/JingleSessionPC.spec.ts` covers session actions (verified: reference/lib-jitsi-meet/modules/xmpp/JingleSessionPC.spec.ts). Fixtures for `crates/bridge`: a JVB `session-initiate` with `bridge-session` and `json-message` sources; a P2P `session-initiate` from a non-focus resource; a `transport-info` with and without `ice-generation`; a `session-terminate` with `reason/gone` + text; a `source-add` with `<source>` children; extdisco:2 and extdisco:1 `services` replies. Store under `xmpp/`.

## Open questions

1. `ice-generation` is a Jitsi-specific transport attribute; confirm its server-side producer (jicofo `IceUdpTransport` colibri2 extension or bridge) so `crates/bridge` emits it identically. Resolve with the jicofo colibri2 session records and jitsi-videobridge `IceHandler` records.
2. Whether the shuffle in fact 13 must be preserved for parity in our own TURN allocation or is client-only. Resolve at deployment-review time.
