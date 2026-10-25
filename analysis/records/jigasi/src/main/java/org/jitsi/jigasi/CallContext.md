---
id: jigasi:src/main/java/org/jitsi/jigasi/CallContext.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/CallContext.java
lang: java
loc: 733
kind: source
priority: 1
target: sip
subsystem: sip.context
status: done
decision: port
risk: medium
requirements: [R-fc-006, R-pr-001]
touchpoints: ["conference@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tracing, opentelemetry, percent-encoding]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["rayo/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/visitor/WebsocketClient.java]]"
---
## Purpose

`CallContext` is the per-call parameter object threaded through one dial-out or dial-in: room JID, tenant/domain split, room password, JWT token, BOSH URL pattern, SIP destination, Rayo extra headers, the generated call resource, and the call-setup tracing span. It also derives the room domain and meeting URL from the room JID.

## In the system

`CallControl` builds it from Rayo dial headers and passes it to `createOutgoingCall` (jigasi:.../CallControl.java:190-248). `SipGateway` builds one on incoming SIP calls and stores it on the `Call` (jigasi:.../SipGateway.java:212-223). `AbstractGateway` keys its session map by it (jigasi:.../AbstractGateway.java:88, 158-168). `JvbConference` reads room JID, domain, password, bosh URL, and the trace span from it constantly (jigasi:.../JvbConference.java:975-976, 1839, 1973-1997, 2078-2093).

## Behavior notes

1. Identity: `ctxId = timestamp + hashCode`, attached to the logger; `toString` is `[ctx=...]` (jigasi:.../CallContext.java:211-216, 636-640). This string prefixes every jigasi log line for the call.
2. `setRoomName` accepts a bare room name or a full room JID; a bare name gets `MUC_SERVICE_ADDRESS` appended when configured (264-282).
3. `update()` (called by `setRoomName`, `setDomain`, `setTenant`, `setMucAddressPrefix`, `setBoshURL`) extracts `roomJidDomain` by stripping a configured MUC prefix (`conference` or `muc` by default), then splits out the tenant when the remainder starts with the tenant or ends with the domain (531-564). When nothing matches it warns and falls back to `domain` (571-575).
4. BOSH URL templating: `{host}` is replaced by the domain or its `BOSH_HOST_OVERRIDE` entry; `{subdomain}` becomes `/tenant` or empty; the token is appended once as `&token=` (578-602). The override map parses `host=override,host2=override2` and is initialized lazily and non-atomically on first construction (218-231).
5. `updateCallResource` generates `callResource` as an 8-hex-digit zero-padded random local part at `tenant.roomJidDomain` (490-512). The comment pins the format the MUC resource must take for jitsi-meet and jicofo expectations. `JvbConference` regenerates it after a connection failure so the new join gets a fresh resource (jigasi:.../JvbConference.java:827-831).
6. `getMeetingUrl` truncates the BOSH URL at `/http-bind` and appends `/roomName` (621-634).
7. Extra headers (Rayo control headers passed to both legs) are first-writer-wins per key and the getter returns an unmodifiable view (647-662).
8. Tracing: a volatile `setupSpan` plus an `AtomicBoolean` guard make span end idempotent across the success and teardown races; `traceEvent` adds events only while the span is open (199-206, 696-732). `AbstractGateway.notifyCallEnded` fails the span if setup never completed (jigasi:.../AbstractGateway.java:150-155).
9. Visitor mode: `requestVisitor` flag set by the demote flow (134, 664-672; jigasi:.../JvbConference.java:2386).
10. Account property names `DOMAIN_BASE`, `MUC_DOMAIN_PREFIX`, `BOSH_URL_PATTERN` are defined here and consumed by the gateway and `JvbConference` account construction (72-83; jigasi:.../JvbConference.java:1839-1841, 1937-1945).

## Rust design

A plain `CallContext` struct with owned `String` fields, constructed once per call and shared as `Arc`. Two deviations, both safe:

1. The mutable-field-plus-`update()` design (facts 3-5) becomes a builder: `CallContextBuilder` accumulates room name, domain, tenant, prefix, and BOSH pattern, then `build()` derives `room_jid_domain`, `call_resource`, and `bosh_url` once. Upstream re-derives on every setter; the derived values are pure functions of those inputs, so deriving at freeze point is equivalent. The one exception is `updateCallResource` re-invocation after connection failure (fact 5), which stays as an explicit `regenerate_call_resource()` method.
2. The setup span becomes a `tracing`/OpenTelemetry span handle with the same end-once guard; `fail_setup_span` sets the error status (fact 8).

Config reads (`MUC_SERVICE_ADDRESS`, `BOSH_HOST_OVERRIDE`) load once at startup into the shared config, not per context construction (the upstream lazy static in fact 4 is racy under construction bursts).

JID types come from `crates/protocol` XMPP types (docs/07 section 3); `room_jid_domain` keeps the string form because it is used as a bare-domain string, not a routed JID.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Derive domain/tenant/bosh/resource once in a builder instead of per-setter `update()` | Removes repeated string scans and JID re-parses per call setup | low | Checklist item 1-2: call setup parses the room JID up to five times upstream (each `update()` at jigasi:.../CallContext.java:531-605); once is enough |

Checklist (docs/10#5): 1. allocations: per call, now a fixed small set. 2. copies: room-name re-parses, removed above. 3. locks: one `synchronized` on extra headers (fact 7); replaced by builder ownership. 4. syscalls: none. 5. at 10x: linear in calls, fine; the lazy static override-map race (fact 4) is what breaks first under a dial storm. 6. techniques: none of sections 2-4 apply; this is control-plane setup state.

## Tests and fixtures

`CallsHandlingTest.testCallControl` and `testIncomingCallWithTraceparentHeader` exercise context construction from dial headers and the trace span (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:334-437, 498-520). Port plus a table test for `update()`: room JID with and without tenant, with prefix `conference`/`muc`/custom, bare name with `MUC_SERVICE_ADDRESS`, and BOSH override. Fixture `rayo/` dial IQ with `JvbRoomName`, `ROOM_PASSWORD_HEADER`, and `X-Traceparent` headers.

## Open questions

1. `DataObject` equality (base class, sip-communicator, not in `reference/`) decides the map-keying semantics in `AbstractGateway`; `unverified`. Resolve from the sip-communicator source before finalizing `CallContextKey`. blocked: port design decision (record the choice at implementation time)
2. Whether the `RANDOM.nextInt() & 0xffff_ffff` resource generation (fact 5) can collide across concurrent calls in one JVM; upstream accepts the risk. The port should draw from a counter or CSPRNG; confirm no wire expectation on randomness. blocked: not answerable from the corpus; needs port-time verification

## 