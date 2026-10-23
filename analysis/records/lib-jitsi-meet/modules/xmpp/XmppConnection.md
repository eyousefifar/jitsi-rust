---
id: lib-jitsi-meet:modules/xmpp/XmppConnection.ts
repo: lib-jitsi-meet
path: modules/xmpp/XmppConnection.ts
lang: ts
loc: 914
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: medium
requirements: [R-cl-001, R-cl-002, R-xs-001, R-xs-003]
touchpoints: ["XMPP over WebSocket (RFC 7395)", "XEP-0198 stream management", "XEP-0199 ping", "SASL PLAIN/ANONYMOUS"]
rust_crates: [nitro-modules]
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ResumeTask.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheLastSuccess.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.stream-management.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.ping.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.rayo.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.disco.js]]"
  - "[[jitsi-meet:config.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.spec.ts]]"
  - "[[lib-jitsi-meet:modules/util/Retry.ts]]"
---
## Purpose

`XmppConnection` is the lib-jitsi-meet wrapper around `Strophe.Connection`. It owns the WebSocket/BOSH transport lifecycle, the XEP-0198 resume ladder, the WebSocket keep-alive and shard check, deferred IQ queuing across reconnects, and the connection-plugin registry (`ping`, `jingle`, `rayo`, `emuc`) (lib-jitsi-meet:modules/xmpp/XmppConnection.ts:122-145, 233-239).

This is a behavior reference, not a port target (analysis/ANCHOR.md; docs/05-client-integration-rn.md). The Rust `xmpp` crate must satisfy this state machine from the server side (docs/03-control-plane.md).

## In the system

`createConnection` in xmpp.ts is the only constructor caller; it appends the JWT token as a `token=` query parameter on the service URL (lib-jitsi-meet:modules/xmpp/xmpp.ts:180-199). xmpp.ts subscribes to `CONN_STATUS_CHANGED` and `CONN_SHARD_CHANGED` (xmpp.ts:352-370). The connection plugins attach through `addConnectionPlugin`, which stores the plugin as a field and calls `init(this)` (XmppConnection.ts:371-374): ping is always added (XmppConnection.ts:233-239); emuc, jingle, and rayo are added by xmpp.ts. `LastSuccessTracker` watches raw stanzas for the ping plugin's dead-peer detection (XmppConnection.ts:212-213; modules/xmpp/StropheLastSuccess.ts:28-45). `ResumeTask` owns the reconnect backoff (XmppConnection.ts:215).

## Behavior notes

1. The constructor registers exactly three SASL mechanisms: Anonymous, Plain, and SHA-1, relying on Strophe's priorities (SCRAM-SHA-1 60, PLAIN 50, ANONYMOUS 20) (XmppConnection.ts:202-206). It caps Strophe retries at 3 instead of the default 5 (XmppConnection.ts:209-210).
2. WebSocket mode is chosen purely by the `ws:`/`wss:` URL prefix (XmppConnection.ts:207). `enableWebsocketResume` defaults to true and `websocketKeepAlive` to 60000 ms (XmppConnection.ts:187, 190).
3. `connected` requires status CONNECTED or ATTACHED, and in WebSocket mode additionally an OPEN socket (XmppConnection.ts:252-257). `send`, `sendIQ`, and `sendPresence` fail fast with `'Not connected'` when this is false (XmppConnection.ts:703-711, 723-731, 794-801).
4. On CONNECTED/ATTACHED the status callback enables stream resume, starts the WS keep-alive (immediately on reconnect, delayed 5 s on first connect), flushes deferred IQs, cancels the resume task, and starts ping (XmppConnection.ts:429-449).
5. On DISCONNECTED it stops ping, then tries XEP-0198 resume. When a resume is scheduled it suppresses the DISCONNECTED status and emits the extended status `RESUMING = 15` instead; only then does it stop the WS keep-alive (XmppConnection.ts:114-116, 450-467).
6. `_maybeEnableStreamResume` enables stream management only over WebSocket, only when the Strophe plugin and the server's XEP-0198 support are present, and only once (no token yet) (XmppConnection.ts:541-559).
7. Resume uses `ResumeTask`: a token present in `streamManagement.getResumeToken()` means the session is resumable. Retries use full jitter: 1.5-3 s, 3-9 s, then 4.5-27 s, gated on network-online, and give up after `MAX_CONNECTION_RETRIES = 3` (XmppConnection.ts:847-872; service/connectivity/Constants.ts:2; modules/xmpp/ResumeTask.ts:77-85). The resume rewrites `previd=<token>` into the service URL and calls `streamManagement.resume()` (ResumeTask.ts:118-143).
8. The WS keep-alive does an HTTP GET against the service URL (rewritten `wss:`->`https:`) or `websocketKeepAliveUrl` with `cache: 'no-store'`, aborted after 10 s. The interval is the configured value plus up to 60 s of random jitter (XmppConnection.ts:95-109, 591-610, 631-671).
9. The keep-alive response's `x-jitsi-shard` header is compared with the configured shard; a mismatch emits `CONN_SHARD_CHANGED` so the app can fully reconnect to the right shard (XmppConnection.ts:651-665; xmpp.ts:360-364).
10. `sendIQ2` returns a Promise and, while disconnected, parks the IQ in `_deferredIQs` with its own timeout that rejects with `undefined`. On reconnect each deferred IQ is re-sent with the remaining time budget computed from its start timestamp (XmppConnection.ts:679-695, 743-769). `disconnect` rejects all deferred IQs with an `'disconnect'` error (XmppConnection.ts:478-483, 502-507).
11. The ping plugin calls `_onPingErrorThresholdExceeded`; in WebSocket mode this kills the socket so the resume ladder takes over (XmppConnection.ts:776-781).
12. `sendUnavailableBeacon` sends a `type='terminate'` BOSH body with an unavailable presence via `navigator.sendBeacon` for page-unload leave, then aborts pending requests (XmppConnection.ts:808-837; called from xmpp.ts:874).
13. `refreshToken(serviceUrl)` swaps the URL and triggers a resume via `streamManagement._interceptDoDisconnect('token_refresh')`. It resolves on CONNECTED with `restored` true, rejects on ERROR, and gives up after 10 s (`TOKEN_REFRESH_TIMEOUT`) (XmppConnection.ts:95-102, 879-909; xmpp.ts:1422-1429).

## Rust design

No port. This file is the client half of the connection contract for `crates/xmpp` (docs/07-rust-port-architecture.md). Consequences for the server:

1. The server must support XEP-0198 enable/resume over WebSocket, keep the resume token valid across a fresh WebSocket + SASL handshake, and honor `previd` in the URL (facts 6-7). The Rust mirror for our headless test client keeps `ResumeTask` semantics: bounded retries (3), full-jitter backoff, network-online gating.
2. Status surface for conformance tests: a client sees `RESUMING` (not DISCONNECTED) while a resume is scheduled (fact 5), and deferred IQs are re-sent with their original deadline (fact 10). The server must tolerate IQs arriving seconds after resume.
3. Keep-alive is an HTTP GET, not an XMPP stanza; the `x-jitsi-shard` response header is load-bearing for shard moves (fact 9). The `crates/xmpp` WebSocket endpoint must answer it with the correct header.
4. Nitro boundary: this class is protocol logic in TS per docs/05-client-integration-rn.md#5.4 [R-cl-003]; a native `xmpp-core` module moves bytes only (docs/10-performance-playbook.md#3 C1). The wire bytes are unchanged [R-cl-001], and a JS fallback path must remain [R-cl-002].

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this file is signaling control flow, not a data path. Per message it does no bulk allocations beyond one promise and one array entry per deferred IQ (XmppConnection.ts:752-767); copies are the serialized stanza only; no locks; syscalls are the socket writes inside Strophe. At 10x scale (per the M5 gate: 10k clients) the recurring cost is the keep-alive GET.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the per-minute keep-alive HTTP GET (XmppConnection.ts:591-610) with keeping the existing XEP-0199 ping interval as the liveness probe, and move shard detection to the ping response or bind response headers | Removes ~170 req/s of LB and Prosody BOSH/WebSocket endpoint load at 10k clients | medium | Checklist item 4/5: one poll per client per minute is pure overhead at scale. Shard detection semantics must be preserved or the app loses shard-move recovery (fact 9); needs a server-side change plus a client fallback. Applies to our own apps only (Nitro era). |

Section 2 packet-path techniques (S1-S8) do not apply: no media bytes here. C1 applies at the Nitro boundary and is recorded there.

## Tests and fixtures

Upstream reference tests (behavior reference, not ported): `modules/xmpp/XmppConnection.spec.ts` covers the resume ladder, deferred IQs, keep-alive, and token refresh (unverified exact coverage). Fixtures our crates need before the xmpp crate passes against a stock client: a WebSocket upgrade + SASL PLAIN capture; an XEP-0198 enable/`<r>`/`<a>` exchange with a resume token; a resume request with `previd` after a socket drop; a keep-alive GET and its `x-jitsi-shard` response; a `token_refresh` resume sequence. These belong to the `xmpp/` fixture set (docs/08 section 8).

## Open questions

1. `streamManagement.resume()` semantics inside Strophe (full re-handshake vs `<resume>` element reuse) depend on the bundled strophe.js fork; confirm against `reference/lib-jitsi-meet` node_modules or the strophe fork used by the build. Resolves fact 7's exact wire shape for the server-side resume handler.
2. Whether `sendUnavailableBeacon` needs CORS preflight-free behavior on our deployment (sendBeacon cannot set headers). Resolve with the deployment config record for `crates/xmpp`.
