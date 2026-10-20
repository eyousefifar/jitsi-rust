---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackController.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackController.kt
lang: kt
loc: 86
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
---

## Purpose

Reduces the target bitrate toward the encoder when the outstanding-data window (congestion window) is overfilled: it multiplies the target by a slowly recovering `encodingRateRatio` that drops while the window is full and climbs back to 1.0 when it drains. Port of WebRTC `congestion_window_pushback_controller.{h,cc}` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackController.kt:22-27).

## In the system

`GoogCcNetworkController` owns the only instance, created when `CongestionWindowConfig.useCongestionWindowPushback()` holds; the defaults (queueSizeMs 350, minBitrateBps 30000) make it active (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt:701-705, 801-812). The controller feeds it outstanding bytes on sent packets and feedback (GoogCcNetworkController.kt:183-184, 306-308), sets the data window on process ticks and feedback (GoogCcNetworkController.kt:138-141, 446-450), and applies `updateTargetBitrate` on the loss-based target before emitting the pushback target rate (GoogCcNetworkController.kt:488-491). The pushback output is what the allocator eventually sees, so it participates in the R-mx-004 chain.

## Behavior notes

1. `updateTargetBitrate` is a pass-through when no window is set or the window is zero (CongestionWindowPushbackController.kt:37-40).
2. `addPacing` is fixed false, so pacing bytes never enter the fill ratio (CongestionWindowPushbackController.kt:41-44, 71); `updatePacingQueue` stores a value nothing reads in the current wiring (fact 7).
3. Fill ratio thresholds: above 1.5 the ratio multiplies by 0.9; above 1.0 by 0.95; below 0.1 it resets to 1.0; otherwise it multiplies by 1.05 capped at 1.0 (CongestionWindowPushbackController.kt:45-55).
4. The output is `target * encodingRateRatio` truncated to Int bps, floored at 30 kbps (`kDefaultMinPushbackTargetBitrateBps`); an original target below the floor passes through unchanged (CongestionWindowPushbackController.kt:56-64, 86).
5. State is exactly five fields: window, outstanding bytes, pacing bytes, ratio, constants (CongestionWindowPushbackController.kt:71-81).
6. The floor constant comes from WebRTC `rate_control_settings` defaults (CongestionWindowPushbackController.kt:84-86).
7. `updatePacingQueue` has a caller in `GoogCcNetworkController.onProcessInterval` only when the message carries `pacerQueue`, which defaults null and is never set by the engine's process loop (CongestionWindowPushbackController.kt:33-35; GoogCcNetworkController.kt:123-125; NetworkTypes.kt:319-322; GoogCcTransportCcEngine.kt:249, 257). The pacing input is therefore inert in this tree.

## Rust design

`struct CongestionWindowPushbackController { add_pacing: bool /* false */, min_pushback_target_bitrate_bps: u32 /* 30000 */, current_data_window: Option<u64> /* bytes */, outstanding_bytes: i64, pacing_bytes: i64, encoding_rate_ratio: f64 }`. Method `update_target_bitrate(&mut self, bitrate_bps: u32) -> u32` with the exact multiplication order of fact 4 so the integer truncation lands identically. Keep bps as integers, not the Bandwidth newtype, to preserve the truncation semantics. No locks; owned by the controller. `update_pacing_queue` can be ported as dead API or dropped with a pointer to fact 7.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs once per sent packet (input store) and once per target-rate change (arithmetic). Allocations: zero. Copies: none. Locks: none. Syscalls: none. At 10x scale, nothing here grows or breaks. No docs/10 section 2-4 technique applies.

None applies: five scalar fields and a multiply per control event (CongestionWindowPushbackController.kt:37-81).

## Tests and fixtures

Port `CongestionWindowPushbackControllerTest.kt`: full window (lines 29-42), normal window (43-52), low-bitrate floor behavior (53-66), and pass-through with no window (67-78). Pure logic; no fixtures.

## Open questions

none
