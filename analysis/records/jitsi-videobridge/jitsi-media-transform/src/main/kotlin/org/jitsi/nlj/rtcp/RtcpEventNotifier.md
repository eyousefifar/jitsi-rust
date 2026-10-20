---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt
lang: kt
loc: 51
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
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
---

## Purpose

The per-transceiver fan-out point for RTCP received and sent events. Internal logic (RR generation, RTT, NACK serving, TCC) subscribes here instead of hooking pipelines directly (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt:23-29).

## In the system

One instance per `Transceiver`, shared by the sender and the receiver (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:87-96). Producers: `RtcpTermination` calls `notifyRtcpReceived` for every sub-packet of a decrypted compound (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:104), and the "RTCP sent notifier" node in the outgoing RTCP pipeline calls `notifyRtcpSent` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:219-225). Listeners registered: `RtcpRrGenerator` and `RembHandler` (RtpReceiverImpl.kt:204-205), `NackHandler` and the transport-cc engine (RtpSenderImpl.kt:197-198), endpoint connection stats (Transceiver.kt:160). Relays register themselves as external listeners (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:278-287, 953-957).

## Behavior notes

1. A listener registers with an `external` flag; an external notification is not delivered to an external listener, which prevents relay-to-relay echo loops (RtcpEventNotifier.kt:30-50).
2. Relayed RTCP is always notified with `external = true` from `Relay` (Relay.kt:953-957), and relay listeners register with `external = true` (Relay.kt:287).
3. Delivery is synchronous in the caller's thread, in registration order (RtcpEventNotifier.kt:40-50). An upstream TODO questions posting to another pool (RtcpEventNotifier.kt:27).
4. The list is a `CopyOnWriteArrayList` of (listener, flag) pairs; registration can happen at runtime (RtcpEventNotifier.kt:29, 36-38).

## Rust design

The notifier collapses into the endpoint task: a `Vec<(listener_id, external)>` of enum variants (`NackHandler`, `RembHandler`, `RtcpRrGenerator`, `ConnectionStats`, `TransportCc`, relay bridge) called directly at the two production sites. Because both production sites run on the per-endpoint ordered task (R-mx-006), the copy-on-write list becomes a plain `Vec` frozen after construction; runtime registration is only needed by relays, which register before traffic starts (Relay.kt:278-287 — unverified whether any path registers later). The external-flag rule of fact 1 must be preserved: it is the loop guard for cascaded bridges. Keep the synchronous in-order delivery of fact 3; the port should not introduce per-listener tasks.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): zero allocations per notification upstream (CopyOnWriteArrayList iteration); no copies; no locks on the read path; no syscalls; at 10x scale nothing here breaks, but every received RTCP sub-packet fans out to five listeners synchronously on the pipeline thread (fact 3).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep fan-out as direct enum dispatch on the endpoint task (no closure boxing) | Removes listener-loop overhead per RTCP packet | low | Docs/10#5 item 3: per-item work moves off indirect calls; behavior unchanged (fact 3) |

## Tests and fixtures

No dedicated upstream test (`tests_to_port` empty for this reason). Port acceptance is behavioral, through the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]], [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]], and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]] tests, plus one unit test asserting the external-suppression rule of facts 1-2.

## Open questions

- Whether any code path adds a listener after the transceiver starts carrying traffic (fact 4). Resolve by grepping `addRtcpEventListener` across the corpus at port time; the sites found today are all construction-time.
