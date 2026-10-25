---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt
lang: kt
loc: 49
kind: source
priority: 1
target: bridge
subsystem: media.transport
status: done
decision: port
risk: medium
requirements: [R-mx-008, R-mx-010]
touchpoints: ["ICE", "single-port UDP"]
rust_crates: [tokio, socket2]
perf_items: 2
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/IceConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
---
## Purpose

Process-wide owner of the single-port UDP harvesters. It creates one `SinglePortUdpHarvester` per eligible local address on `videobridge.ice.udp.port` and exposes them as an immutable list (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ice/Harvesters.kt:21, 40-47). `healthy` is simply "at least one harvester exists" (lines 23-24).

## In the system

`Main` triggers lazy init at startup, initializes mapping (STUN) harvesters, and closes on shutdown (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:90, 250, 256). Every `IceTransport` adds all single-port harvesters to its ICE agent (IceTransport.kt:1003). `JvbHealthChecker` reads `healthy` and the harvester local addresses (JvbHealthChecker.kt:51, 64). This is the concrete realization of the single-port demux model, requirement R-mx-008.

## Behavior notes

1. Creation is lazy through the `INSTANCE` holder; `init()` exists only to trigger it (Harvesters.kt:33-36, 40).
2. `SinglePortUdpHarvester.createHarvesters(port)` binds the port on every usable local address; an empty result is only warned, not fatal (Harvesters.kt:41-44). The bridge then reports unhealthy via the health checker.
3. `healthy` means `singlePortHarvesters.isNotEmpty()` — nothing more (Harvesters.kt:23-24).
4. `close()` closes every harvester and is idempotent in effect through the lazy holder (Harvesters.kt:26-28, 38). Ice4j bind/receive mechanics are upstream: unverified here, see the IceTransport record for the demux side.
5. The list is immutable after creation; agents receive the same harvester objects (Harvesters.kt:21, IceTransport.kt:1003).

## Rust design

A `OnceLock<Harvesters>`-style global created by `Main` at startup: bind the configured UDP port on each eligible interface address with `socket2` (`SO_REUSEADDR`/`SO_REUSEPORT` semantics must match ice4j's single-port binding behavior; verify against ice4j `SinglePortUdpHarvester` when porting `IceTransport`). Each harvester becomes an owned socket handed to the single-port demux task designed in [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]. `healthy` stays a derived check: at least one bound socket. Shutdown closes all sockets and aborts the demux task.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this file allocates once at startup; per-packet cost is zero here (receiving lives in ice4j, upstream of this record). Copies, locks, syscalls per item: none in this file. At 10x scale nothing in this file breaks; the demux task does.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Bind one socket and demux in userspace instead of one socket per address (preserves upstream behavior when addresses differ; only adopt if single-bind matches deployment reality) | One receive loop, enables S2 batching | medium | Checklist 4: batching needs one socket; upstream creates one harvester per address (Harvesters.kt:41). Wire behavior is unchanged either way (docs/10#2 S2) |
| Set socket receive buffer sizes explicitly at creation | Fewer drops under join storms | low | Checklist 5: the UDP socket is the first drop point at scale; size must be measured, default kept in config |

## Tests and fixtures

No upstream unit test exists for this class (checked). Acceptance: a unit test that `healthy` is false before init and true after binding to a loopback port, plus the health-check integration from [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt]]. Fixtures none; the socket behavior is environment-dependent.

## Open questions

1. Does ice4j's `createHarvesters` filter addresses (skip loopback? IPv6 scope?) — the address filter logic is upstream ice4j, not in this tree. Resolve when the ice4j behavior spec lands in the corpus; the Rust port must match the filtered address set because candidate advertisement is wire-visible. Currently unverified. resolved: ice4j IS cloned: host harvesting filters interfaces via HostCandidateHarvester.isInterfaceAllowed — loopback and down interfaces excluded, plus allowed-interface config (reference/ice4j/src/main/java/org/ice4j/ice/harvest/HostCandidateHarvester.java:224-278); SinglePortUdpHarvester.createHarvesters iterates the allowed addresses (AbstractUdpListener.java:97-105)
