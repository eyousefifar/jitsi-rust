---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/sctp/SctpConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/sctp/SctpConfig.kt
lang: kt
kind: source
loc: 33
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: port
risk: low
requirements: [R-mx-005]
touchpoints: [SCTP datachannel transport]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
---
## Purpose

Two configuration flags for SCTP: `videobridge.sctp.enabled` (whether SCTP is signaled and used) and `videobridge.sctp.max-channels`. A singleton read through the jitsi metaconfig layer. `enabled` gates the SCTP half of the bridge-channel fallback behind the primary WebSocket channel ([R-mx-005], docs/02-media-plane.md#7).

## In the system

Five consumers read `enabled`: `Endpoint` (whether to build a `DcSctpHandler`, and in `createSctpConnection`) (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:148, 720), `Relay` at the same two points (relay/Relay.kt:174, 494), `DcSctpHandler.consume` (dcsctp/DcSctpHandler.kt:38), the `DcSctpTransport` companion (dcsctp/DcSctpTransport.kt:114, 122, 134), and `Colibri2ConferenceHandler` for endpoint and relay `<sctp>` validation and the relay WebSocket-or-SCTP check (colibri2/Colibri2ConferenceHandler.kt:103, 215, 441). `maxChannels` has no consumer in this tree (unverified for other jitsi repos).

## Behavior notes

1. `enabled` defaults through `JitsiConfig.newConfig` under key `videobridge.sctp.enabled`; the metaconfig layer resolves legacy fallbacks (SctpConfig.kt:22-25).
2. `maxChannels` is declared under `videobridge.sctp.max-channels` but unused in `jvb/src/main` (SctpConfig.kt:27; grep of jvb/src/main shows no reader).

## Rust design

Not a class. Two entries in the `bridge` crate settings struct (docs/07-rust-port-architecture.md#4): `sctp_enabled: bool` (default true, unverified — upstream default comes from the reference.conf of the deployment, not this file) and `max_channels: u16`. Consumers read the shared config once at startup; the endpoint task snapshots the flag at construction, matching fact 1's use at Endpoint.kt:148. Drop `maxChannels` unless a consumer appears; keep the key in the config schema for compatibility.

## Performance opportunities

None applies. Read-once configuration, no data path (docs/10-performance-playbook.md#5 item 6).

## Tests and fixtures

No upstream test. Covered indirectly by `Colibri2ConferenceHandlerTest.kt` and the endpoint SCTP tests. The Rust port needs one config-parse test per key.

## Open questions

1. The default value of `enabled` as deployed. Resolve by reading the shipped `reference.conf` in jitsi-videobridge resources. Currently unverified. resolved: deployed default is enabled = true (reference.conf:246-248, 'Whether SCTP data channels are enabled')
