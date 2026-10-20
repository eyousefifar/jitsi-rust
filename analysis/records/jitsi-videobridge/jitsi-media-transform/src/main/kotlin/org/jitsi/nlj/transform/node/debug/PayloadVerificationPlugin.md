---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/PayloadVerificationPlugin.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/PayloadVerificationPlugin.kt
lang: kt
kind: source
loc: 57
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: drop
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/NodePlugin.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
---

## Purpose

Debug `NodePlugin` that detects unintended payload modification. It compares the payload-verification string snapshotted on `PacketInfo` with a freshly computed hash of the packet's bytes at every node boundary, and warns when a node changed the payload without declaring it.

## In the system

Installed and removed by the static switch `Node.enablePayloadVerification`, which also flips `PLUGINS_ENABLED` and `PacketInfo.enablePayloadVerification` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:147-158). Between-node invocation comes from `Node.next()` (Node.kt:106-118). The failure count is surfaced in node stats JSON (Node.kt:318). `RtpParser` calls `resetPayloadVerification` after re-typing so intentional object swaps are not flagged (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:74). Who calls the static switch at runtime: unverified (no caller found in the main tree).

## Behavior notes

1. The check runs only when verification is enabled and the snapshot is non-null (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/PayloadVerificationPlugin.kt:43-46).
2. The verification string is `"len=<length> hashCode=<segment hash>"` of the packet's bytes; computing it hashes the whole segment, which is why the feature is opt-in (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:40-42; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:167-171).
3. On mismatch: warn log naming the offending node, increment the atomic `numFailures`, and re-baseline the snapshot so checking continues (PayloadVerificationPlugin.kt:47-54).
4. `getStatsJson` reports `num_payload_verification_failures` (PayloadVerificationPlugin.kt:36-41).

## Rust design

Drop this class. Reason: it is a debugging aid for a Kotlin-specific hazard, hidden in-place mutation of a shared byte array, and it has no wire-visible behavior. In Rust, each node receives the packet by mutable borrow or by owned handle; unintended payload edits are caught by unit tests asserting bytes at stage boundaries, and the intentional-edit sites (SRTP, rewriters, header edits) are exactly the places with declared in-place mutation. If a runtime equivalent is ever wanted, it is a debug-mode assertion in the pipeline runner that hashes the payload before and after each stage, compiled behind a feature flag; no port of the plugin machinery is needed.

## Performance opportunities

None applies: when disabled, the cost is one boolean check per packet boundary (PayloadVerificationPlugin.kt:44-45); when enabled, it is an intentional debug hash per node (docs/10-performance-playbook.md#5, checklist item 1).

## Tests and fixtures

None to port. The Rust replacement is per-stage byte-equality assertions in existing pipeline tests, which need no fixture beyond the `rtp/` set already planned in the parser records.

## Open questions

- none
