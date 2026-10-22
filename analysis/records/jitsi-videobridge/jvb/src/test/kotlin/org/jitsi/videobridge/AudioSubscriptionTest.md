---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt
lang: kt
loc: 398
kind: test
priority: 2
target: bridge
subsystem: media.audio
status: done
decision: port
risk: low
requirements: [R-mx-002]
touchpoints: ["ReceiverAudioSubscription@bridge-channel"]
rust_crates: [rustc_hash]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscription.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionManagerTest.kt]]"
---

## Purpose

Unit suite for one `AudioSubscription`: `isSsrcWanted` semantics per mode and incremental `onConferenceSourceAdded`/`onConferenceSourceRemoved` behavior.

## In the system

No mocks of the subscription itself; tests build subscriptions with source descriptors and SSRC sets. Manager-level effects live in AudioSubscriptionManagerTest.

## Behavior notes

1. None returns false for any SSRC before and after conference source changes; All returns true for any SSRC including unknown 9999 (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt:30-86).
2. Include returns true only for SSRCs of sources in the include list; an empty include list wants nothing (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt:90-119).
3. Exclude returns true for every source not in the exclude list; an empty exclude list wants everything (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt:123-151).
4. `onConferenceSourceAdded` extends Include/Exclude subscription SSRC sets only for sources matching the current criteria; None/All ignore it; `onConferenceSourceRemoved` drops removed SSRCs (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/AudioSubscriptionTest.kt:155-230).

## Rust design

Port as `crates/bridge/tests/audio_subscription_test.rs` over the ported `AudioSubscription` enum. Table-drive the mode x source x ssrc expectations; reuse the manager suite's vectors.

## Performance opportunities

none applies — set-membership semantics test.

## Tests and fixtures

Port fully; SSRCs 1001-1004/9999 and source names source1-source4 are the vectors.

## Open questions

none
