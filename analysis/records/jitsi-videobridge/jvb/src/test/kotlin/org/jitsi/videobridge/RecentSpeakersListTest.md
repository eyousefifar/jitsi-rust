---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/RecentSpeakersListTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/RecentSpeakersListTest.kt
lang: kt
loc: 73
kind: test
priority: 2
target: bridge
subsystem: control.speech-activity
status: done
decision: port
risk: low
requirements: []
touchpoints: ["active-speaker"]
rust_crates: []
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/RecentSpeakersListTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/RecentSpeakersList.kt]]"
---

## Purpose

Table test for the bounded most-recent-speakers list (`RecentSpeakersList`) used to rank endpoints.

## In the system

Pure data-structure test, no mocks. `RecentSpeakersList` is consumed by ConferenceSpeechActivity ordering (see SpeechActivityTest record).

## Behavior notes

1. `promote` returns true only when the order actually changes: promoting an already-front element returns false and leaves the list untouched (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/RecentSpeakersListTest.kt:24-30).
2. Promotions move the speaker to the front and keep the rest in recency order: a,b,c,d sequence yields [d,b,c] (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/RecentSpeakersListTest.kt:31-47).
3. The list is bounded: with size 3, a fifth promotion evicts the oldest and keeps exactly [e,d,c] (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/RecentSpeakersListTest.kt:51-57).

## Rust design

Port as `crates/bridge/tests/recent_speakers_list_test.rs` over an equivalent `RecentSpeakersList<T>` (VecDeque-backed). Copy the promote/expectation pairs verbatim.

## Performance opportunities

none applies — small-structure unit test.

## Tests and fixtures

Port as-is; the promote→list table is the vector set.

## Open questions

none
