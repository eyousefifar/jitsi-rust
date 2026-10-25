---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt
lang: kt
kind: source
loc: 279
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: adapt
risk: medium
requirements: [R-mx-001, R-mx-006, R-mx-008, R-ar-010]
touchpoints: [DTLS-SRTP fingerprints, SCTP datachannel transport]
rust_crates: [str0m, tokio, bytes, serde_json]
perf_items: 2
tests_to_port: []
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
---
## Purpose

The `jvb`-side owner of one DTLS stack per endpoint or relay. It queues incoming DTLS bytes from ICE, drives the handshake, applies the peer's fingerprint and `setup` role, describes our own fingerprint for signaling, and forwards decrypted application data (SCTP) and encrypted outgoing data between the `DtlsStack` and the handlers the caller installs. It also counts dropped packets when a handler is missing.

## In the system

`Endpoint` constructs one with `CryptexConfig.endpoint` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:187); `Relay` mirrors it (relay/Relay.kt:224). The ICE layer demultiplexes datagrams (`looksLikeDtls`) and calls `enqueueBuffer` (Endpoint.kt:470-476); on ICE-writable the endpoint starts the handshake on the IO pool (Endpoint.kt:492-495). Handler wiring lives in `setupDtlsTransport`: decrypted data goes to the SCTP pipeline, encrypted data to `iceTransport.send`, and handshake completion to `transceiver.setSrtpInformation` (Endpoint.kt:517-543). Transport updates from `Colibri2ConferenceHandler` reach `setRemoteFingerprints` and `setSetupAttribute` through `Endpoint.setTransportInfo` (Endpoint.kt:793-805). The crypto itself is `DtlsStack` ([jitsi-videobridge:jitsi-media-transform/.../DtlsStack.kt]); this class is glue, stats, and buffer plumbing. The wave-3 DtlsStack record cites the setup-attribute path at DtlsTransport.kt:160-184.

## Behavior notes

1. Incoming DTLS bytes go through a 128-slot `PacketQueue` on the IO pool. The queue handler runs `dtlsDataReceived` (into the stack), always returns the buffer to the `BufferPool`, and `tryAdd` takes ownership of rejected buffers so nothing leaks (DtlsTransport.kt:70-98).
2. The stack copies the data handed to it, so the pooled buffer can be recycled immediately after `processIncomingProtocolData` (DtlsTransport.kt:82-84).
3. Stack-to-transport wiring: decrypted data increments a receive counter, then reaches the installed `incomingDataHandler` or a dropped-no-handler counter; outgoing data reaches `outgoingDataHandler` or a sent-drop counter; `handshakeComplete` sets `dtlsHandshakeComplete = true` before forwarding profile, role, and keying material (DtlsTransport.kt:103-136).
4. `startDtlsHandshake` warns when the role is still unknown (no `setup` attribute applied yet) and starts the stack anyway; a thrown error is logged and swallowed, leaving the transport to time out upstream (DtlsTransport.kt:138-153).
5. `setSetupAttribute` maps the peer's Jingle `setup` to our role: peer `active` -> we act as server, peer `passive` -> we act as client; other values are logged as errors and ignored. It runs on every transport update that carries a fingerprint, including ICE restarts and trickled candidates, so re-applying the current role must be a no-op (DtlsTransport.kt:155-184).
6. `setRemoteFingerprints` ignores an empty map, so a later transport update without fingerprints cannot wipe previously installed certificates (DtlsTransport.kt:186-194).
7. `describe` writes the fingerprint element: setup `passive` when we are the DTLS server, `active` when client, `actpass` when no role yet; our fingerprint, hash function, and the optional `cryptex` flag (DtlsTransport.kt:196-215).
8. `isConnected` is exactly "handshake complete"; `stop` runs once via compare-and-set and closes the stack (DtlsTransport.kt:62-63, 230-235).
9. `getDebugState` reports the four counters, running flag, role name, and connection state (DtlsTransport.kt:237-255).

## Rust design

Adapted to str0m: docs/07-rust-port-architecture.md#3.1 keeps DTLS inside `bridge::transport` behind str0m ([R-ar-010]); the `DtlsStack` record already decided `adapt` for the crypto core. What survives from this file is the glue contract, not the class:

- A `DtlsTransport` struct per endpoint task owning the str0m DTLS handle. The three handler interfaces become typed channels or direct calls inside the endpoint task; the dropped-no-handler counters stay (they are debug-visible, fact 9).
- The 128-slot queue becomes a bounded channel of pooled buffer handles; ownership semantics of fact 1 (never leak a rejected buffer) map to `bytes::BytesMut` pool discipline (docs/10#2 S1).
- Facts 5 and 6 are wire-visible signaling rules and are ported verbatim: setup mapping incl. idempotent re-apply, actpass before role selection, and never wiping fingerprints on empty updates (DtlsStack.kt idempotence, DtlsStack record fact 1).
- Fact 4's swallow-and-log becomes an explicit `Result` surfaced to the endpoint state machine; the observable behavior (transport fails, no IQ error) must stay.
- Keying material flows into SRTP exactly as `setSrtpInformation` does today (Endpoint.kt:537-539); duplicate-sequence tolerance is the SRTP layer's rule ([R-mx-001]).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): DTLS packets are handshake plus SCTP traffic, never RTP, so this is not the media hot path. Allocations: one queue slot per packet, pool-recycled buffers (facts 1-2). Copies: one copy into the DTLS stack per packet (fact 2), which str0m also requires for its TLS record layer — acceptable. Locks: the queue serializes on the IO pool; no mutex in this class. Syscalls: sends happen in `IceTransport`, not here. At 10x scale, only join storms multiply DTLS volume (handshakes), and 128 slots bound the queue.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Feed DTLS bytes from the endpoint's ordered task instead of a shared IO-pool queue | Removes one queue hop and pool wakeup per DTLS packet | low | Checklist item 3: ordered per-endpoint processing already serializes this path (R-mx-006, docs/10#2 S3) |
| Keep pooled buffer ownership across the str0m DTLS call (return to pool in a guard) | No per-packet buffer loss on early return or panic | low | Checklist item 1: allocation count stays zero; upstream guarantees it manually (fact 1), a drop guard makes it structural (docs/10#2 S1) |

## Tests and fixtures

No dedicated upstream unit test for this class; DTLS behavior is covered by `jitsi-media-transform`'s `DtlsTest.kt` and `DtlsStackRoleTest.kt` (see the DtlsStack record). The glue needs `dtls/` fixtures: a recorded ICE-demultiplexed DTLS handshake (both roles), a transport update without fingerprints after one with fingerprints (fact 6), and setup re-application (fact 5). These gate the medium risk.

## Open questions

1. Whether any deployment tooling reads the debug counters of fact 9 by name. Resolve by checking `/debug` consumers as in the DcSctpTransport record. Currently unverified. blocked: external tooling survey (same blocker as DcSctpTransport #2); the port keeps the debug counters by name
