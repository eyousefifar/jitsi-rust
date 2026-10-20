---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkController.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkController.kt
lang: kt
loc: 102
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcFactory.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
---

## Purpose

Defines the controller contract of the GoogCC2 stack: the config passed at creation, the message-callback interface, and the factory interface. It is the WebRTC `network_control.h` shape (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkController.kt:22-25).

## In the system

`GoogCcNetworkController` implements `NetworkControllerInterface`; `GoogCcNetworkControllerFactory` implements `NetworkControllerFactoryInterface` (GoogCcNetworkController.kt:57-60; GoogCcFactory.kt:35-37). `GoogCcTransportCcEngine` is the only production driver: it calls `create` once and then pushes every message through the interface (GoogCcTransportCcEngine.kt:61-72, 81-87, 96, 180, 218, 246-257). The test fixture drives the same interface without the engine (GoogCcNetworkControllerTest.kt:124-130). This is the seam that lets docs/07-rust-port-architecture.md#3.3 port the estimator core independently of RTCP parsing.

## Behavior notes

1. `NetworkControllerConfig` carries `parentLogger`, `diagnosticContext`, initial `constraints: TargetRateConstraints`, and `streamBasedConfig: StreamsConfig` (NetworkController.kt:29-44).
2. The starting rate in `constraints` must be set even though the field is nullable; it seeds the controller state (NetworkController.kt:33-38). `GoogCcNetworkController` relies on this: it dereferences `config.constraints.startingRate!!` (GoogCcNetworkController.kt:732).
3. `NetworkControllerInterface` declares ten callbacks: network availability, route change, process interval, remote bitrate, RTT update, sent packet, streams config, target-rate constraints, transport loss, transport packets feedback (NetworkController.kt:52-88).
4. Every callback returns a `NetworkControlUpdate` synchronously; results are return values, not observer callbacks (NetworkController.kt:54-85).
5. Two WebRTC callbacks are omitted with comments: `onReceivedPacket` and `onNetworkStateUpdate` (NetworkController.kt:73, 87).
6. Implementations are not thread-safe. The interface must be used in a non-concurrent fashion (NetworkController.kt:46-51).
7. `NetworkControllerFactoryInterface` has two methods: `create(config)` and `getProcessInterval()` (NetworkController.kt:90-102).

## Rust design

Port as a Rust trait with `&mut self` methods, one per callback: `trait NetworkController { fn on_transport_packets_feedback(&mut self, report: TransportPacketsFeedback) -> NetworkControlUpdate; ... }`. The `&mut self` receiver encodes fact 6 by ownership instead of documentation. Message and update types come from the NetworkTypes.kt record. Return updates by value. No async and no I/O in the trait; the controller is a pure state machine, which keeps it testable without sockets (docs/07-rust-port-architecture.md#3.1 sans-IO style). Keep the factory as `fn create(config) -> impl NetworkController` plus a `const PROCESS_INTERVAL`; see the GoogCcFactory.kt record. The dropped callbacks of fact 5 stay dropped; adding them back would be dead code.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Interface file; no code runs here. Costs live in the implementations (docs/10-performance-playbook.md#5 item 6) |

## Tests and fixtures

No test targets this file directly. `GoogCcNetworkControllerTest.kt` exercises the interface end to end through the factory (GoogCcNetworkControllerTest.kt:124-130) and is the port gate for the trait shape. No fixtures needed; all inputs are constructed in memory.

## Open questions

none
