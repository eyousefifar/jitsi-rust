---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt
lang: kt
loc: 355
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: adapt
risk: high
requirements: [R-mx-006, R-mx-008, R-ar-010]
touchpoints: [DTLS-SRTP fingerprints, SRTP, SCTP datachannel transport]
rust_crates: [str0m, ring, tokio, bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt"]
fixtures_needed: ["dtls/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsClient.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsServer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsRole.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/CertificateInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsClientImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/TlsServerImpl.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
---
## Purpose

The DTLS endpoint used per transport: it owns the handshake role, bridges the push-style incoming packet path to BouncyCastle's pull-style API through a queue, verifies the remote certificate against signaled fingerprints, and exposes application-data send/receive after the handshake. It never touches sockets.

## In the system

`jvb`'s `DtlsTransport` wraps one `DtlsStack` per endpoint (and per relay), wires the three handlers, and owns a 128-slot `PacketQueue` that feeds it from the ICE layer on the IO pool (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt:70-98, 103-136). `Endpoint` demultiplexes ICE datagrams with `looksLikeDtls` (first byte 20..63) and enqueues DTLS bytes; on ICE-writable it starts the handshake on the IO pool (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:470-476, 492-495; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PacketUtils.kt:23-32). Transport updates from Colibri2 install remote fingerprints and re-apply the peer `setup` attribute (Endpoint.kt:793-805). Decrypted application data carries the SCTP/bridge channel (docs/02-media-plane.md#3.3).

## Behavior notes

Role negotiation (the actpass/active/passive machine):

1. `actAsServer`/`actAsClient` are idempotent per direction: re-applying the current role returns false and keeps the existing role object; a real change returns true and replaces it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt:128-163). This matters because the peer re-signals `setup` on every transport update (DtlsStack.kt:119-127).
2. Changing the role after the handshake started only logs a warning (DtlsStack.kt:170-174).
3. Mapping lives in the caller: peer `setup=active` means the peer is client, so the bridge takes `actAsServer`; peer `passive` means the bridge takes `actAsClient`; an unknown value is logged as an error (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt:160-184).
4. Until a role exists, `describe` advertises `setup=actpass` with the local fingerprint and hash; once the role is server it advertises `passive`, once client `active` (DtlsTransport.kt:200-211).
5. `start` blocks on a latch until a role is set, runs `role.start()` (the whole handshake), then drains the queue once to catch data that arrived before the transport was assigned (DtlsStack.kt:176-193).

Packet path:

6. Incoming DTLS bytes are copied into a pool buffer and offered to a fair 50-slot queue; on overflow the packet is dropped and counted (`numPacketDropsQueueFull`), then the drain loop runs anyway (DtlsStack.kt:92-93, 256-269, 279).
7. The drain loop receives into one reused 1500-byte scratch buffer with a 1 ms wait, copies any plaintext into a fresh pool buffer, and repeats until nothing is pending (DtlsStack.kt:222-241).
8. `DatagramTransportImpl.receive` polls the queue, truncates with a warning if the caller's buffer is smaller, and returns the buffer to the pool; `send` forwards straight to `outgoingDataHandler` (DtlsStack.kt:305-325). Limits imitate `UDPTransport`: receive 1500-20-8, send 1500-84-8 (DtlsStack.kt:327-335).
9. `sendApplicationData` writes through the negotiated transport; before the handshake it is a no-op (DtlsStack.kt:218-220).

Certificate and verification:

10. Each stack snapshots the process-wide `CertificateInfo` at construction so a global refresh does not swap certificates mid-connection (DtlsStack.kt:60-64).
11. The companion refreshes the shared certificate when older than one day, on an ad-hoc thread (DtlsStack.kt:286-295).
12. `verifyAndValidateRemoteCertificate` throws on a null certificate and otherwise runs the RFC 8122 fingerprint check of the DtlsUtils record; a throw aborts the handshake (DtlsStack.kt:208-216; DtlsClient.kt:45-56).
13. `close` shuts down the queue and returns every queued buffer to the pool (DtlsStack.kt:195-203).

Timeout and retransmission:

14. The handshake is bounded by the configured 30-second timeout passed through the role implementations (TlsClientImpl.kt:132; TlsServerImpl.kt:119; jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:47-49). DTLS flight retransmission inside that window is BouncyCastle-internal: the tree only calls `DTLSClientProtocol.connect`/`DTLSServerProtocol.accept` (DtlsClient.kt:35, 45) and contains no retransmit timer of its own (grep of jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls).

## Rust design

`decision: adapt`: the BouncyCastle plumbing goes, but this stack's externally visible contract is the spec for `bridge::transport::dtls` (docs/07-rust-port-architecture.md#3.1, R-ar-010; docs/09-rustdesk-transport-lessons.md#3.3 transports race but crypto lives at endpoints).

- One `DtlsEndpoint` per endpoint transport task. str0m's sans-IO DTLS replaces the blocking handshake thread and the push/pull queue: incoming datagrams go straight into `handle_input`, and str0m emits handshake records and alerts as output events. The 50-slot queue becomes the endpoint's existing bounded channel (R-mx-006); keep the drop-and-count behavior under backpressure instead of blocking.
- Role handling becomes an enum with `set_role(DtlsRole) -> bool` that is idempotent per direction (fact 1) and `advertised_setup()` returning actpass/passive/active (fact 4). The peer-setup mapping of fact 3 stays in the Colibri2 transport-update handler. This is the actpass negotiation RustDesk performs implicitly at connect time; here it is signaled explicitly, so no race heuristic is needed (docs/09#3.3).
- Certificate: one process-wide `CertBundle` refreshed after 24 hours behind an `RwLock`/`arc-swap`; each endpoint pins whichever bundle it started with (facts 10-11).
- Verification: keep the RFC 8122 hash-preference loop and exact string comparison from the DtlsUtils record, applied to the peer certificate str0m reports. Failure closes the endpoint.
- The 30-second handshake deadline becomes a tokio timeout around the endpoint's DTLS setup phase (fact 14).
- SCTP application data after the handshake flows through the same endpoint task to the sctp crate; the 1500-byte receive scratch disappears because str0m hands back owned buffers.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: two upstream — the queue copy (DtlsStack.kt:257-259) and the plaintext copy out of the scratch buffer (DtlsStack.kt:230-231). The Rust port can be zero-copy-in, one-buffer-out because str0m accepts borrowed input and yields owned output.
2. Copies: two per incoming DTLS packet before decryption; removable as above.
3. Locks/channels per item: one queue offer and one pool return (DtlsStack.kt:260, 319). The endpoint-owned design makes it one channel hop (S3).
4. Syscalls: none here; the socket lives below in ICE.
5. At 10x scale: DTLS traffic is handshake plus SCTP datachannel JSON — low rate; queue overflow (fact 6) is the first failure and stays a counter.
6. Techniques: S1 (pool discipline, no per-packet scratch copies) and S3 (endpoint-owned bounded channel).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Feed borrowed datagrams into str0m instead of queue-copying into pool buffers | Removes one copy and one allocation per DTLS packet | low | Handshake and SCTP frames are short-lived; copying before decrypt is pure overhead (docs/10#2 S1) |
| Replace blocking receive thread with endpoint-task polling | Removes one blocked thread per endpoint | low | A blocked pull thread per endpoint is exactly what per-endpoint task ownership avoids (docs/10#2 S3) |

## Tests and fixtures

Port `DtlsTest` — in-memory loopback of two stacks in both roles with application data each way, plus the post-handshake role re-apply assertions (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsTest.kt:38-118). Port `DtlsStackRoleTest` — set, keep, and replace semantics (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/dtls/DtlsStackRoleTest.kt:30-66). Fixture: a `dtls/` pcap of a stock Chrome client negotiating with the bridge, to verify the str0m swap emits equivalent flights and the same setup-attribute sequence.

## Open questions

- str0m's behavior when the peer changes the DTLS setup after the handshake: upstream only warns (fact 2). Resolve during M2 by checking str0m's API for role immutability once the handshake starts.
