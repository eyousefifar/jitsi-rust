---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt
lang: kt
loc: 646
kind: test
priority: 2
target: bridge
subsystem: media.audio
status: done
decision: port
risk: medium
requirements: [R-mx-002]
touchpoints: ["ReceiverAudioSubscription@bridge-channel", "audio-sources-map"]
rust_crates: [rustc_hash]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscriptionManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt]]"
---

## Purpose

Conference-level suite for `AudioSubscriptionManager`: per-endpoint want/deny decisions per SSRC, subscription modes (All/None/Include/Exclude), explicit-subscription source tracking, endpoint removal cleanup, and debug state.

## In the system

Complements the unit-level AudioSubscriptionTest with manager-level index behavior (`isEndpointAudioWanted`, `isExplicitlySubscribed`). Uses mock endpoints; SSRC vectors 1001/1002/1003 and names source1-source3 recur throughout.

## Behavior notes

1. Include-mode: only listed sources are wanted for that endpoint; unlisted SSRCs answer false and other endpoints are independent (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt:39-65).
2. All wants every known SSRC but not unknown SSRC 9999; None wants none; Exclude wants all but the listed ones (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt:68-94).
3. `isExplicitlySubscribed` is true only for sources named by an Include subscription; All/None/Exclude do not register explicit subscriptions, and subscription changes update the tracked set (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt:99-179).
4. Endpoint removal cleans up its source entries and debug state stays queryable (contexts at lines 183+ and the Debug state context; edge cases include synthetic-source resolution by name, see literal "be resolvable by name only while known, and only when synthetic").

## Rust design

Port as `crates/bridge/tests/audio_subscription_manager_test.rs`. Mirror the context tree: basic modes, explicit tracking, removal, synthetic sources, debug state. Keep SSRC/name vectors identical for reviewability.

## Performance opportunities

none applies — lookup-correctness test; hot-path costs are covered in the source record.

## Tests and fixtures

Port fully. Vectors: SSRCs 1001-1003/9999, source names source1-source3, and the four mode names.

## Open questions

none
