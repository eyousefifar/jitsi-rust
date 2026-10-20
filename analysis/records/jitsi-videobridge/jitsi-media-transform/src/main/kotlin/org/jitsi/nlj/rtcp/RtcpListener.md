---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java
lang: java
loc: 34
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
---

## Purpose

A two-method observer interface for RTCP events: packet received (with receive time) and packet sent. Both methods have default no-op bodies so implementors override only what they need (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java:30-33).

## In the system

It is written in Java on purpose: Kotlin default interface methods were not visible to Java implementors at the time, so the interface lives in Java to serve both languages (RtcpListener.java:24-29). [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]] is the dispatcher. Implementors in the media transform: [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]], [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]], [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]] (NackHandler.kt:42; RembHandler.kt:33; RtcpRrGenerator.kt:70), plus `EndpointConnectionStats` and the transport-cc engine (Transceiver.kt:160; RtpSenderImpl.kt:198).

## Behavior notes

1. `rtcpPacketReceived(RtcpPacket, Instant?)` — the receive time is nullable because pipeline timestamps are optional (RtcpListener.java:31).
2. `rtcpPacketSent(RtcpPacket)` (RtcpListener.java:32).
3. Implementations filter by RTCP subtype themselves; the interface carries no type routing (NackHandler.kt:51-55; RembHandler.kt:40-45).

## Rust design

This interface has no Rust counterpart file of its own; its contract ports into the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]] design. Preferred shape: the closed enum of listener variants (`NackHandler`, `RembHandler`, `RtcpRrGenerator`, `ConnectionStats`, `TransportCc`, relay bridge), because a closed set avoids dynamic dispatch on the RTCP path. Fallback shape if the relay listener set must stay open: `trait RtcpListener { fn rtcp_received(&mut self, ..) {} fn rtcp_sent(&mut self, ..) {} }` — Rust traits carry default methods, so the original Java-interop reason for this file's language (RtcpListener.java:24-29) does not apply. `received_time: Option<Instant>` keeps fact 1's nullability. The observable contract is facts 1-3 only; nothing else ports.

## Performance opportunities

None applies. The interface has no code on any path. The dispatch cost question lives in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]].

## Tests and fixtures

Nothing to port; the file has no tests. Coverage comes from the implementors' tests (linked records).

## Open questions

none
