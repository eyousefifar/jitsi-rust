---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/RecentSpeakersList.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/RecentSpeakersList.kt
lang: kt
kind: source
loc: 71
priority: 1
target: bridge
subsystem: control.speech
status: done
decision: port
risk: low
requirements: []
touchpoints: ["DominantSpeakerEndpointChangeEvent"]
rust_crates: [vec-queue]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/RecentSpeakersListTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConferenceSpeechActivityConfig.kt]]"
---

## Purpose

An ordered history of recently active speakers. `promote` moves one speaker to the front. `recentSpeakers` exposes the top `numRecentSpeakers` in promotion order. `removeAllExcept` drops speakers that left the conference.

## In the system

Only `ConferenceSpeechActivity` constructs it. It creates one list of `AbstractEndpoint` with capacity `ConferenceSpeechActivityConfig.recentSpeakersCount + 1`, so the dominant speaker plus N recents fit (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java:91-92). `promote` runs on every dominant-speaker change (ConferenceSpeechActivity.java:194). `removeAllExcept` runs when endpoints leave (ConferenceSpeechActivity.java:329). The exposed list feeds `recentSpeakersChanged` events, which `Conference` broadcasts as `DominantSpeakerMessage` and uses to send keyframes to the new speaker (Conference.java:626-644). The class holds no lock; `ConferenceSpeechActivity` guards it with its own lock (ConferenceSpeechActivity.java:321-342).

## Behavior notes

1. The internal list keeps every promoted speaker, not just the top N, so removal does not lose order information (RecentSpeakersList.kt:27-36).
2. `promote` removes the endpoint if present, inserts it at index 0, and returns whether `recentSpeakers` changed. An endpoint already at index 0 returns false; an endpoint re-promoted from a position past `numRecentSpeakers` returns true (RecentSpeakersList.kt:44-51).
3. `removeAllExcept` snapshots `recentSpeakers`, removes every entry not in `retain`, and reports whether the exposed list changed (RecentSpeakersList.kt:58-62).
4. `recentSpeakers` is a computed property: `list.take(numRecentSpeakers)`, allocation per read (RecentSpeakersList.kt:67-68).
5. `isRecentSpeaker` recomputes `recentSpeakers` and does a linear scan (RecentSpeakersList.kt:70).
6. The default `numRecentSpeakers` is `recent-speakers-count + 1` with `recent-speakers-count = 10`, so 11 entries are exposed (ConferenceSpeechActivityConfig.kt:23-24; reference.conf:362; ConferenceSpeechActivity.java:92).

## Rust design

`RecentSpeakersList<T: Eq + Clone>` as a plain struct with `Vec<T>`. `promote` is `Vec::remove` plus `Vec::insert(0, ..)`; `recent_speakers()` returns a slice iterator capped at `n`, not a new allocation. The `+1` sizing rule stays at the call site, not in the type. Ownership: the list lives inside the per-conference speech-activity state in the conference actor task (docs/07 section 4 item 4), so no lock is needed in the port.

Equality on endpoint identity must match upstream `equals` semantics (`AbstractEndpoint` identity). The port compares endpoint IDs, which is stronger and safe.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Return an iterator from `recent_speakers` instead of `take`-allocating a list per read | Removes one allocation per speech event and per endpoint removal | low | Checklist item 1: this runs per dominant-speaker change and per conference membership change, not per packet, but events spike during active-speaker churn (docs/10#5) |

Not a packet-path type. Section 2 techniques S1-S9 do not apply.

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/RecentSpeakersListTest.kt` (73 lines). It covers the promote return flags and ordering (RecentSpeakersListTest.kt:22-35 and on), plus the removal and slice cases. Pure logic; no fixture.

## Open questions

- None.
