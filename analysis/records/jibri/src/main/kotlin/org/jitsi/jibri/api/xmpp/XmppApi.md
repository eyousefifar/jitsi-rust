---
id: jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt
lang: kt
loc: 528
kind: source
priority: 1
target: recorder
subsystem: recorder.api
status: done
decision: port
risk: high
requirements: [R-fc-006, R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [tokio, quick-xml, tracing, serde_json]
perf_items: 3
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt"]
fixtures_needed: ["jibri/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/CallUrlInfo.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriIqHelper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/XmppUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/BadRequestPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingParamsPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriStatusPacketExt.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/config/JibriConfig.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt]]"
---
## Purpose

`XmppApi` is jibri's primary control plane. It joins the `jibribrewery` MUC (and an optional SIP MUC) in each configured XMPP environment, answers `JibriIq` start/stop requests by calling `JibriManager`, replies with the PENDING/ON/OFF IQ protocol, publishes busy/health presence, and stops the service when the control connection dies (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:68-78). docs/03-control-plane.md#3 step 17 describes this flow from the focus side.

## In the system

`Main` constructs it with the manager, the parsed XMPP environment configs, and the status manager, then calls `start` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:148-154). It implements `IQListener` and drives `MucClientManager` (jitsi-xmpp-extensions hosts the jibri IQ types this file registers). Statuses arrive from `JibriStatusManager` via callback (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:153).

## Behavior notes

1. Registration at start: `JibriStatusPacketExt`, `BadRequestPacketExt`, `RecordingParamsPacketExt` providers plus `JibriIqProvider`; then an initial presence from the current overall status (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:143-153).
2. One MUC client per configured host string `host[:port]`; the host is the client id, so multiple hosts per environment each get a client (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:160-206). `trustAllXmppCerts` disables certificate verification and `securityMode` can disable TLS (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:179-192).
3. Each client joins the recording MUC and the optional SIP MUC (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:194-202).
4. Connection lifecycle: on `closed`/`closedOnError`, if the active session's environment context matches the dead client's environment, stop the service — jicofo will not reuse this session (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:100-128). Connect/reconnect/ping events feed metrics only (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:86-98).
5. Routing: a non-`JibriIq` stanza gets a `bad-request` error; a `JibriIq` from an unknown environment gets `bad-request`; actions other than START/STOP get `bad-request` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:229-258).
6. Start protocol: respond to the start IQ immediately with a result `status=PENDING`; later async `set` IQs carry `ON` (running), `OFF` (finished), or `OFF` + `failure_reason` + `should_retry` (error) (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:272-318, 354-395; jitsi-xmpp-extensions:.../jibri/JibriIq.java:26-38). `sipAddress` is echoed in every follow-up (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:360, 377, 385).
7. Busy start: result `OFF`, `failure_reason=busy`, `should_retry=true` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:294-300). Generic start error: `OFF`/`error`/`should_retry=true` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:310-317). Unsupported mode: `OFF`/`error`/`should_retry=false` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:303-309).
8. BadRequest compatibility: when the request carries `supports_bad_request`, a validation failure answers synchronously `OFF`/`error`/`should_retry=false` plus a `BadRequestPacketExt` detail. Without it, jibri answers `PENDING` and reports the failure 200 ms later on the async path, because an old jicofo treats any synchronous non-PENDING result as unexpected and retries the doomed request elsewhere (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:320-352). The 200 ms delay beats handing the stanza to the socket; it is not a network-round-trip guarantee (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:341-345).
9. Async error IQs include `BadRequestPacketExt` only when the requester opted in (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:362-366).
10. Stop: call `stopService` (blocking until stopped), then result `OFF` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:401-407).
11. Start dispatch by `mode()`: FILE (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:437-449), STREAM with `streamid` -> RTMP URL and `you_tube_broadcast_id` -> viewing URL normalization (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:451-481), SIPGW with `sipaddress`/`displayname` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:483-494). The stream key is redacted before logging (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:466-467, 524-525).
12. Room JID -> `CallUrlInfo` conversion uses the environment's `stripFromRoomDomain`, `xmppDomain`, and `baseUrl` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:420-425). `rtcstats_enabled` becomes the extra URL param `config.analytics.rtcstatsEnabled` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:430-433). `app_data` is parsed from JSON into `AppData` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:426-428).
13. Recording params arrive as a `RecordingParamsPacketExt` child read as strings; validation is deferred to `RecordingProfiles.resolve` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:506-522).
14. Presence publication filters EXPIRED via `shouldBeSentToMuc` (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:213-220; jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/JibriStatusExts.kt:68-71).

## Rust design

Module `recorder::api::xmpp` in the `recorder` crate, with the stanza model in `crates/protocol::jibri` (docs/07 section 3; quick-xml serialization). One environment = one connection task set: an XMPP client task (from the `xmpp` crate's client stack) that joins the MUCs, publishes presence from a `watch` channel, and forwards parsed `JibriIq` stanzas into the manager's command channel. Handling maps 1:1 to facts 5-11: `handle_iq` builds the result IQ and replies; the ON/OFF follow-ups are sent on the same connection when the manager's status watch fires, keyed by the original request's from+session.

The 200 ms delayed error report of fact 8 becomes `tokio::time::sleep(200ms)` then send — keep the semantics, including the "best-effort ordering" caveat, since old-jicofo compat is the whole point. Connection-death stopping (fact 4) is a per-connection task ending that compares environment context with the active session before issuing `Stop`.

Error taxonomy as one enum: `Busy`, `BadRequest(detail)`, `UnsupportedMode`, `Internal`, each carrying its `should_retry` from facts 7-8. Keep the PENDING-then-async-OFF shape exactly; it is the wire contract jicofo's `JibriClient` parses (docs/03-control-plane.md#3 step 17, R-fc-009).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One shared JSON mapper for `app_data` (upstream builds a `jacksonObjectMapper()` per start request, jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:427) | Removes per-request mapper construction | low | Checklist item 1: per-message allocation; serde is amortized anyway |
| Parse the IQ once into a typed struct; serialize the response once | Two XML serializations per control exchange instead of build-tree + toXML twice | low | Checklist items 1-2: control plane is per-message; brewery fan-out multiplies presence writes |
| Amortized presence: skip identical presence publications (watch dedup) | Fewer MUC broadcasts on status flapping | low | Checklist item 6: event-dedup technique; keep first publication and every real change |

Checklist (docs/10#5): 1. per-IQ allocations: several; count reducible to ~1 output buffer. 2. copies: stanza bytes twice (parse + serialize); acceptable at IQ rates. 3. locks: none beyond the manager task queue. 4. syscalls: socket writes batched by the XMPP client task. 5. at 10x: hundreds of jibri instances each with few IQs; the MUC broadcast of presence is the first cost to grow — dedup helps. 6. technique: async state machine + batching (docs/10#2).

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt` (jibri:src/test/kotlin/org/jitsi/jibri/api/xmpp/XmppApiTest.kt covers start pending/on/off, busy, and mode dispatch against a fake MUC client). Required fixtures (`jibri/`): start IQ (file/stream/sipgw variants), PENDING result IQ, ON/OFF follow-up set IQs, busy result with `should_retry=true`, `supports_bad_request` sync-reject pair, and the EXPIRED-filtered presence case. This is the risk:high gate.

## Open questions

1. `MucClientManager` lives outside the cloned repos (not under reference/); its reconnect semantics are cited only through this file's usage. Resolve by locating its source (jitsi metaconfig/xmpp utils repo) when porting the MUC client, or by deriving the contract from `MucClient` usage here (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:86-133). Currently unverified beyond this file. blocked: locating its source (jitsi metaconfig/xmpp utils repo) when porting the muc client, or by deriving the contract from `mucclient` usage here (jibri:src — not answerable statically in this pass
2. `YOUTUBE_URL` base and `isRtmpUrl` live in `service/impl/StreamingJibriService.kt`; confirm the exact constant when that record is written. blocked: needs live capture or deployment survey — not statically answerable

## 