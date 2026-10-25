---
id: lib-jitsi-meet:modules/xmpp/strophe.stream-management.ts
repo: lib-jitsi-meet
path: modules/xmpp/strophe.stream-management.ts
lang: ts
loc: 526
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: high
requirements: [R-xs-003, R-cl-001, R-cl-002]
touchpoints: ["XEP-0198 stream management (urn:xmpp:sm:3)", "enable/enabled", "r/a acks", "resume/resumed/failed", "previd"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/xep-0198/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ResumeTask.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheLastSuccess.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua]]"
---
## Purpose

The XEP-0198 client state machine, hooked into Strophe by monkey-patching `connect`, `_doDisconnect`, `disconnect`, `xmlOutput`, and `_onStreamFeaturesAfterSASL`. It counts sent and received stanzas, keeps an unacknowledged-stanza queue, answers server `<r>` requests, and drives the full resume flow: `enable resume='true'` -> token -> reconnect with `previd` -> `resumed` -> unacked replay (lib-jitsi-meet:modules/xmpp/strophe.stream-management.ts:77-98, 235-254, 297-365).

This file is the primary client oracle for the `crates/xmpp` XEP-0198 implementation (docs/07-rust-port-architecture.md, [R-xs-003]).

## In the system

Registered as the `streamManagement` connection plugin at module import (strophe.stream-management.ts:526); `XmppConnection` imports it for the side effect and consumes it through `_stropheConn.streamManagement` (lib-jitsi-meet:modules/xmpp/XmppConnection.ts:9, 541-559, 847-872). `ResumeTask` calls `getResumeToken()` and `resume()` (ResumeTask.ts:118-143); `XmppConnection.refreshToken` calls `_interceptDoDisconnect('token_refresh')` to force a resume path (XmppConnection.ts:879-909). `LastSuccessTracker` reads raw input independently of these counters.

## Behavior notes

1. Namespace is `urn:xmpp:sm:3`; support is detected from a `<sm/>` element in the stream features after SASL (strophe.stream-management.ts:109, 291-295).
2. `enable(resume)` requires support and CONNECTED, sends `<enable xmlns resume/>`, flushes, then pauses Strophe's send queue (strophe.stream-management.ts:186-195).
3. `<enabled resume='true' id='X'>` stores token `X`; a resume request that is not granted stores no token (strophe.stream-management.ts:384-392).
4. Counters: `_clientSentStanzasCounter` counts outbound iq/presence/message through the `xmlOutput` hook; `_clientProcessedStanzasCounter` counts inbound iq/presence/message through a global handler; `_serverProcesssedStanzasCounter` mirrors the last server `h` (strophe.stream-management.ts:117-137, 374-382, 428-438, 513-517).
5. Every counted outbound stanza enters `_unacknowledgedStanzas` unless it is already queued (identity check); an `<a>`/`<resumed>` `h` shifts that many entries and notifies `addAcknowledgedStanzaListener` callbacks (strophe.stream-management.ts:440-467, 488-511).
6. Ack validation: `h` lower than the previous value throws, and a delta larger than the queue length throws (strophe.stream-management.ts:440-449). Both are hard client errors.
7. `requestResponseInterval = 5`: after every 5th queued stanza an `<r>` is sent through a 1 ms `setTimeout` (strophe.stream-management.ts:97, 498-509). `autoSendCountOnEveryIncomingStanza` (default false) would instead answer `a` after every inbound stanza (strophe.stream-management.ts:89, 428-438, 482-486).
8. Server `<r>` is answered with `<a h=clientProcessed/>` only while stream management is enabled (strophe.stream-management.ts:469-486).
9. A graceful `disconnect()` clears the resume token, so resume happens only after an abnormal drop (strophe.stream-management.ts:256-259). `_doDisconnect` snapshots handlers, timed handlers, and the JID when a token exists and the socket was live, and drops Strophe's send buffer so the resume replay is the single source of resend (strophe.stream-management.ts:261-283).
10. `resume()` requires a token and DISCONNECTED state, sets `explicitResourceBinding`, flags `_resuming`, and re-invokes the original `connect` with the stored arguments (strophe.stream-management.ts:205-217).
11. On the reconnect the plugin sends `<resume xmlns h=clientProcessed previd=token/>` when Strophe reaches BINDREQUIRED, restoring the stored JID and re-registering the snapshotted handlers (strophe.stream-management.ts:337-360).
12. `<resumed h=...>` acks stanzas, sets `do_bind=false`, `authenticated=true`, `restored=true`, resends all unacknowledged stanzas, and raises CONNECTED (strophe.stream-management.ts:404-426).
13. `<failed>` raises Strophe ERROR with the error child's tag name and disconnects; any ERROR status also clears the resume token (strophe.stream-management.ts:361-364, 394-402). This is why `XmppConnection` treats a missing token as non-resumable.
14. Without a token, CONNECTED or DISCONNECTED resets counters and re-registers the `r`/`a`/incoming handlers (strophe.stream-management.ts:297-335).

## Rust design

No port. This is the wire-level contract the `crates/xmpp` server must satisfy [R-xs-003]; it also feeds docs/07's XEP-0198 design:

1. Server flow parity: advertise `<sm xmlns='urn:xmpp:sm:3'/>` post-SASL (fact 1); answer `enable` with `enabled resume='true' id=<opaque token>` when resumption is allowed (fact 3); accept `resume h previd` after a fresh stream and SASL and answer `resumed h` without requiring resource binding (facts 11-12); answer `failed` for a stale token (fact 13).
2. Because clients replay every unacknowledged stanza after `resumed` (fact 12), the server must treat iq/presence/message redelivery as possible duplicates — dedupe by iq `id` where semantics demand it (MUC join, conference IQ) or accept idempotent replays.
3. The server's own unacked queue (client->server direction) must send `<r>` on a bounded cadence and validate client `h` monotonicity like fact 6; a non-monotonic client `h` is a stream error.
4. Rust mirror for the headless test client: `StreamManagement { sent: u32, received: u32, server_h: u32, unacked: VecDeque<Vec<u8>> }` with facts 4-8; the counters wrap modulo 2^32 per XEP-0198.
5. Wire bytes are unchanged by any of this [R-cl-001]; a native `xmpp-core` module would own this state machine with a JS fallback [R-cl-002] (docs/10-performance-playbook.md#3 C1).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per stanza the cost is one push or shift on the unacked queue plus a counter increment (facts 4-5); copies are the retained DOM elements; no locks; no syscalls. At 10x scale (100+ occupants, busy MUC) the unacked queue holds every stanza sent within one ack window.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Move the counter/ack bookkeeping into the native `xmpp-core` module and hand JS typed `ack(n)` events instead of hooking `xmlOutput` per stanza (strophe.stream-management.ts:239-241, 374-382) | Removes per-stanza JS callback overhead and DOM element retention in the queue | medium | Checklist items 1 and 3: bookkeeping per stanza on the JS thread is pure overhead at large rooms; the queue can hold serialized bytes in native. Must preserve exact h semantics (facts 4-8) and keep a JS fallback [R-cl-002]. |

## Tests and fixtures

Upstream reference tests: `modules/xmpp/ResumeTask.spec.ts` covers the resume scheduling half (verified: reference/lib-jitsi-meet/modules/xmpp/ResumeTask.spec.ts). Fixtures for `crates/xmpp` under `xmpp/xep-0198/`: stream features with `<sm/>`; `enable`/`enabled` with and without `resume='true'`; an `<r>`/`<a>` exchange with `h`; a drop and `resume` with `previd` answered by `resumed h` (no bind); the same answered by `failed` with a reason; an unacked-stanza replay trace; a non-monotonic `h` error case.

## Open questions

1. The upstream `resume` element is sent at BINDREQUIRED using Strophe's `explicitResourceBinding` (facts 10-11); confirm the exact stanza order (stream restart, SASL, features, resume vs bind) against the bundled strophe.js build so `crates/xmpp` accepts both orderings. Resolve by reading the strophe.js fork in the client build.
2. Whether the token-refresh resume (`_interceptDoDisconnect` with a condition argument, XmppConnection.ts:902) sends anything different on the wire. The condition appears client-internal; verify with the strophe.js source (unverified). — blocker: needs live observation or the referenced external source
