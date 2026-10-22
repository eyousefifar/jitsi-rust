---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/relay/RelayedPacketInfo.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/relay/RelayedPacketInfo.java
lang: java
loc: 39
kind: source
priority: 1
target: bridge
subsystem: media.routing
status: done
decision: adapt
risk: low
requirements: []
touchpoints: ["RTP", "RTCP", "Octo"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
---

## Purpose

A `PacketInfo` subclass tagging a packet that arrived from a `Relay` with the `meshId` of the mesh it came from (RelayedPacketInfo.java:22-38). The tag is the relay-loop breaker.

## In the system

`Relay` wraps every packet received from a remote relay in this type (Relay.kt:397, 612-627); `RelayedEndpoint.handleIncomingPacket` enqueues it (RelayedEndpoint.kt:198). Consumers: `Relay.wants` drops a tagged packet whose mesh equals its own (Relay.kt:972), which is what stops a cascade from echoing packets between bridges; `Conference.sendOut` treats these like any other packet (Conference.java:1371-1436).

## Behavior notes

1. The only state is the nullable `meshId`, immutable after construction (RelayedPacketInfo.java:27-38). Everything else is inherited from `PacketInfo` ([jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]).

## Rust design

Not a separate type: add `mesh_id: Option<String>` (or a small `MeshId` newtype) to the port's `PacketInfo` metadata, or keep a `Relayed` variant in the packet-source enum. Decision: `adapt` — a dedicated subclass exists only because Java lacked sum types; an enum field expresses the same fact with one allocation less. The observable behavior (loop prevention by mesh equality) is unchanged.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Carry `mesh_id` as an `Arc<str>`/enum inside the existing packet metadata instead of a subclass instance | One heap object per relayed packet removed | low | Checklist 1: every relayed packet allocates this wrapper today (docs/10#2 S1) |

## Tests and fixtures

Behavior is covered by the Relay port tests (mesh filtering). Fixture worth capturing: a two-relay cascade replay (`octo/`) where a packet from mesh A must not be forwarded back to mesh A. No unit test upstream for this class.

## Open questions

none
