---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ice/TransportUtils.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/ice/TransportUtils.java
lang: java
loc: 46
kind: source
priority: 1
target: bridge
subsystem: transport.ice
status: done
decision: replace
risk: low
requirements: []
touchpoints: ["ICE"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
---

## Purpose

One static helper: `canReach(Component, RemoteCandidate)` answers whether any local candidate of an ICE component can reach a remote candidate, per ice4j's own reachability notion (TransportUtils.java:38-45).

## In the system

The single caller is `IceTransport` when adding remote candidates: it skips candidates that cannot be reached before touching the possibly-running ICE agent, so the agent is not mutated with junk and the return value stays consistent (IceTransport.kt:893-905). The reachability primitive itself is ice4j (`LocalCandidate.canReach`), not this file.

## Behavior notes

1. It is a stream `anyMatch` over `component.getLocalCandidates()` delegating to `LocalCandidate.canReach` (TransportUtils.java:42-45). No caching, no locking.

## Rust design

The Rust ICE layer (str0m-based, docs/07 section 3) does not expose ice4j candidate objects, so this helper is absorbed: candidate-pair reachability is a property of the ICE agent's check lists there. Decision: `replace` — the *behavior* (do not add unreachable remote candidates) is preserved inside the ICE adapter; the helper itself has no port. If a low-level ICE shim is ever needed, this is a one-line iterator any-match.

## Performance opportunities

none applies — the function runs once per signaled remote candidate during setup, never per packet.

## Tests and fixtures

Covered implicitly by the IceTransport port tests. None to port. No upstream test exercises this file in isolation; that is the written reason for empty `tests_to_port`.

## Open questions

none
