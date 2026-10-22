---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/PotentialPacketHandler.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/PotentialPacketHandler.java
lang: java
loc: 37
kind: source
priority: 1
target: bridge
subsystem: media.routing
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: ["RTP", "RTCP"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/PotentialPacketHandler.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt]]"
---

## Purpose

The two-method interface (`wants(PacketInfo)`, `send(PacketInfo)`) that lets `Conference.sendOut` fan a packet out over heterogeneous receivers — local endpoints, relays, and exporter sinks — without knowing their types (PotentialPacketHandler.java:22-37).

## In the system

Implementors: `Endpoint` (Endpoint.kt:1005 wants, 949 send -> transceiver), `Relay` (Relay.kt:968 wants, 993 send), and the exporter handlers reached through `ExporterWrapper.getPacketHandlers` (Conference.java:1413-1425). The only consumer is `Conference.sendOut`/`handleIncomingPacket` (Conference.java:1371-1436, 1490-1514).

## Behavior notes

1. `wants` answers "would you forward this packet"; `send` takes ownership of the `PacketInfo` given (PotentialPacketHandler.java:26-36).
2. The clone-for-all-but-last discipline in `sendOut` (Conference.java:1374-1378) relies on `wants` being a pure, cheap query and `send` being the last touch of the buffer. `Endpoint.wants` runs the BitrateController accept decision inside the query (Endpoint.kt:1005-1035), so a "no" there is final.
3. PLI/FIR routing also uses the interface for the resolved target (Conference.java:1490-1514).

## Rust design

```rust
trait PotentialPacketHandler: Send + Sync {
    fn wants(&self, packet: &PacketInfo) -> bool;
    fn send(&self, packet: PacketInfo);
}
```

Implemented by the endpoint handle, the relay handle, and exporter sinks. `wants` must stay non-blocking; anything expensive belongs behind the endpoint's own queue (R-mx-006). The trait replaces the Java interface one-to-one; no behavior change.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep `wants` allocation-free and lock-free (snapshot reads, no map iteration inside) | Zero per-candidate overhead in the fan-out loop | low | Checklist 1 and 3: `wants` runs once per (packet, candidate); it is the innermost loop of the bridge (docs/10#2) |

## Tests and fixtures

Interface with no upstream test of its own; that is the written reason for empty `tests_to_port`. Behavior is covered indirectly by the Conference record's `sendOut` path tests, so no file is ported.

## Open questions

none
