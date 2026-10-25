---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt
lang: kt
kind: source
loc: 204
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: replace
risk: medium
requirements: [R-mx-005, R-mx-006, R-ar-010]
touchpoints: [SCTP datachannel transport]
rust_crates: [str0m, tokio, serde_json, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/sctp/SctpConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
---
## Purpose

Owns one dcsctp4j socket for an endpoint or relay: creates it, feeds incoming packets, sends messages, drives timers, and exposes SCTP metrics. `DcSctpBaseCallbacks` supplies the socket's clock, randomness, timers, and the "should not happen" event logging shared by all bridge SCTP sockets. Every method takes one lock; the socket is not thread-safe.

## In the system

`Endpoint.createSctpConnection` and `Relay.createDcSctpConnection` construct it and start it with their `SctpCallbacks` subclass (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:722-725; relay/Relay.kt:502-511). Creation is triggered by `Colibri2ConferenceHandler` seeing `<sctp>` on an endpoint or relay create (colibri2/Colibri2ConferenceHandler.kt:214-235, 440-455). Incoming packets arrive from `DcSctpHandler`; outgoing SCTP packets leave through the callback into `DtlsTransport.sendDtlsData` (Endpoint.kt:1246-1258). Datachannel messages ride this transport, the parity fallback of the primary WebSocket channel ([R-mx-005], docs/02-media-plane.md#7).

## Behavior notes

1. All lifecycle and data operations (`start`, `handleIncomingSctp`, `stop`, `connect`, `send`, `handleTimeout`) serialize on one lock (DcSctpTransport.kt:46-85).
2. Incoming packets are passed to the socket as buffer, offset, length — no copy before the JNI boundary (DcSctpTransport.kt:55-60).
3. `send` on a stopped (null) socket returns `kErrorShuttingDown` instead of failing (DcSctpTransport.kt:75-79).
4. Socket options: `maxTimerBackoffDuration = 3000` ms (value copied from Chrome), and both `maxRetransmissions` and `maxInitRetransmits` unset, i.e. unlimited — because faster retransmits would otherwise time the association out, and association timeouts are not handled here; peer-connection timeouts live higher up (DcSctpTransport.kt:118-131).
5. `DEFAULT_SCTP_PORT = 5000`; the companion factory and default options refuse to initialize when `SctpConfig.enabled` is false (DcSctpTransport.kt:112-139).
6. `getDebugState` maps socket metrics to JSON: packet/message counts, retransmits, cwnd, srtt, peer rwnd, peer implementation, message interleaving, zero checksum, negotiated stream counts (DcSctpTransport.kt:87-110).
7. Base callbacks: time from an injectable `Clock`, randomness from `ThreadLocalRandom`, and timers via `ATimeout`; unexpected events (connection restarted, stream resets) are logged, not acted on (DcSctpTransport.kt:142-173).
8. `ATimeout` holds the transport through a `WeakReference` to break JNI reference cycles; it schedules on the scheduled pool and then runs `handleTimeout` on the IO pool, because a timer firing can trigger sends (DcSctpTransport.kt:175-203).
9. Inherited constraint from the callers: receive callbacks (`OnMessageReceived`) execute while the socket lock is held, so endpoints queue received datachannel messages instead of processing inline, to avoid deadlock when two endpoints send to each other (Endpoint.kt:1262-1273).

## Rust design

Replaced: this file exists only to bridge Java to the C++ dcsctp library over JNI. docs/07-rust-port-architecture.md#3.1 selects str0m, which implements SCTP data channels natively ([R-ar-010]); STATE.md's port rule for this boundary is "extract behavior, not code". The behavior to reproduce exactly: socket options of fact 4 (3 s max timer backoff, unlimited retransmits — str0m exposes SCTP timers internally, so verify its backoff ceiling against this value), port 5000, the `SendStatus` contract of fact 3, and the debug-state field names of fact 6 (they appear in `/debug` output). The WeakReference timer plumbing of fact 8 disappears: str0m drives its own timers from the event loop (docs/07-rust-port-architecture.md#4 item 5). Fact 9's queue-then-process rule must survive in whatever callback shape str0m gives: never block inside an SCTP receive callback (R-mx-006). One `SctpTransport` per endpoint task removes fact 1's lock.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one lock per send and per receive (fact 1); zero data copies (fact 2); no syscalls here (the DTLS layer sends). SCTP carries bridge-channel JSON and datachannel messages, so per-packet volume is far below RTP.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Own the SCTP association in the endpoint's ordered task; no mutex | Removes one lock acquire per SCTP packet in each direction | low | Checklist item 3: ordered per-endpoint processing already serializes access (R-mx-006, docs/10#2 S3) |
| Keep received-message processing off the SCTP callback path (queue, process in task) | Prevents cross-endpoint deadlock under load; keeps callback latency flat | low | Upstream hit this deadlock and fixed it by queuing (fact 9, Endpoint.kt:1266-1271); preserve the fix by construction |

## Tests and fixtures

No dedicated upstream test for this class; it is exercised through endpoint datachannel tests (see the `Endpoint.kt` record). The Rust replacement needs an interop fixture (`dtls/` plus SCTP): a recorded SCTP-over-DTLS handshake and a datachannel message exchange with a stock client. This fixture gates the medium risk.

## Open questions

1. Whether str0m's SCTP implementation exposes a timer-backoff ceiling matching the 3000 ms of fact 4, and configurable retransmission limits. Resolve by reading str0m's `SctpAssociation` API during M2. resolved: str0m's SCTP config exposes with_max_init_retransmits/with_max_data_retransmits(None = unlimited) for WebRTC (reference/str0m/src/sctp/snap.rs:12-20, 74); RTO backoff details live in str0m's sctp module — the port uses str0m's defaults and documents the 3000 ms comparison in review
2. Exact set of metrics fact 6 lists that external tooling consumes. Resolve by checking `/debug` consumers in jitsi-meet deployment tooling. Currently unverified. blocked: external tooling survey (deployment /debug consumers) — resolve at deployment time; the port keeps all listed metrics
