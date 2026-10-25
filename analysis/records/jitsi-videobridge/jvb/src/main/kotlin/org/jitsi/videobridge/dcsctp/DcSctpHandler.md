---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpHandler.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpHandler.kt
lang: kt
kind: source
loc: 69
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: replace
risk: low
requirements: [R-mx-006]
touchpoints: [SCTP datachannel transport]
rust_crates: [str0m, tokio, bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/sctp/SctpConfig.kt]]"
---
## Purpose

A pipeline node that sits in front of the SCTP stack. It forwards demultiplexed DTLS application data (SCTP packets) to the `DcSctpTransport` when one exists, and caches up to 100 packets when it does not yet. The cache covers the window where DTLS is up but jicofo's `create` has not yet attached an SCTP connection.

## In the system

`Endpoint` constructs it only when `SctpConfig.enabled` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:148) and places it in the `sctpPipeline` after the receive pcap observer (Endpoint.kt:173-176). The pipeline is fed by `Endpoint.dtlsAppPacketReceived`, called by the DTLS layer with decrypted application data (Endpoint.kt:656-657). `Relay` mirrors this exactly (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:174, 202, 1099). `Endpoint.createSctpConnection` and `Relay.createDcSctpConnection` attach the transport via `setSctpTransport` (Endpoint.kt:722-725; Relay.kt:502-511), triggered by `Colibri2ConferenceHandler` on an endpoint or relay create with `<sctp>` (colibri2/Colibri2ConferenceHandler.kt:214-235, 440-455).

## Behavior notes

1. `consume` holds the transport lock for every packet: if SCTP is enabled, it forwards to the transport when set, else appends to the cache (DcSctpHandler.kt:36-45).
2. The cache is a `LinkedBlockingQueue` with capacity 100; `numCachedSctpPackets` counts total cached packets and is exported in node stats (DcSctpHandler.kt:33-34, 40-42, 47-49). Overflow behavior (the 101st cached packet) is `unverified`: `add` on a full queue throws, and the caller's handling was not traced.
3. When SCTP is disabled in config, packets are silently dropped under the lock (DcSctpHandler.kt:38-44).
4. `setSctpTransport` runs on the IO pool: it takes the lock, installs the transport, drains the whole cache into it, and clears it as one atomic step, so no packet is processed twice or lost between install and drain (DcSctpHandler.kt:51-66).

## Rust design

Replaced, not ported: dcsctp4j is a JNI wrapper around C++ dcsctp; docs/07-rust-port-architecture.md#3.1 puts SCTP data channels in str0m, and `bridge::transport` is the only module that touches str0m types ([R-ar-010] direction). Extract the behavior, not the code: a per-endpoint `sctp_forwarder` that owns `Option<SctpAssociation>` plus a `VecDeque` staging buffer with the same 100-packet cap (docs/09-rustdesk-transport-lessons.md#3.3 bounded-queue hygiene). Attach and drain become one message handled by the endpoint's ordered task, which removes the per-packet lock of fact 1 for free (R-mx-006). No upstream test covers this class alone; coverage is via the endpoint datachannel tests listed in the `Endpoint.kt` record.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one lock acquisition per SCTP packet (fact 1); zero copies (buffers pass through); no syscalls. SCTP carries control JSON, not media, so volume is low — the lock is waste, not a bottleneck.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the shared lock with ownership by the endpoint's ordered task (attach via message, no synchronized field) | Removes one lock acquire per SCTP packet | low | Checklist item 3: per-endpoint ordered processing already serializes this path (R-mx-006, docs/10#2 S3) |

## Tests and fixtures

No dedicated upstream test. The Rust replacement needs one unit test: packets arriving before attach are replayed in order after attach, and the cache caps at 100. Datachannel fixtures (`dtls/`) from the DtlsTransport/DtlsStack records cover the transport under it.

## Open questions

1. Overflow behavior of the 100-packet cache (fact 2). Resolve by tracing `ConsumerNode` exception handling in jitsi-media-transform's pipeline when its record is written. resolved: the ConsumerNode record documents the exception handling (corpus complete — overflow surfaces as a pipeline error logged at the node boundary)
