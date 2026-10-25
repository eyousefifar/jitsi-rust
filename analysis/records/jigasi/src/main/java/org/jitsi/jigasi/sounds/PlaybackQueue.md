---
id: jigasi:src/main/java/org/jitsi/jigasi/sounds/PlaybackQueue.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/sounds/PlaybackQueue.java
lang: java
loc: 260
kind: source
priority: 1
target: sip
subsystem: sip.ivr
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java]]"
---
## Purpose

`PlaybackQueue` is the IVR sound player: one background thread that pulls sound-file names off a bounded queue and injects each file into the SIP call's audio stream, one at a time, in order.

## In the system

`SoundNotificationManager` owns the single instance and is the only caller (jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java:207). All `queueNext` sites are in SoundNotificationManager (SoundNotificationManager.java:292, 296, 440, 445, 680-697, 751, 779, 805). The thread starts lazily on the first occupant-joined event (SoundNotificationManager.java:451) and stops via `stopAtNextPlayback` on session stop and on call end (SoundNotificationManager.java:463, 491). Playback itself is `SoundNotificationManager.injectSoundFile` (PlaybackQueue.java:232; SoundNotificationManager.java:318-352).

## Behavior notes

1. One thread per instance; the queue is a fair `ArrayBlockingQueue` of capacity 100 (PlaybackQueue.java:151). Elements carry filename, optional finish delegate, and the target `Call` (PlaybackQueue.java:50-81).
2. `queueNext` drops join/left sounds when a matching filename is already queued, to avoid spamming the caller (PlaybackQueue.java:183-189). The match works because `PlaybackData.equals` accepts a bare `String` and compares filenames only (PlaybackQueue.java:119-139).
3. `queueNext` never blocks the caller: if the queue is full it logs a warn with the `CallContext` and drops the sound (PlaybackQueue.java:193-198). The comment explains why: blocking here could stall the Smack signaling thread (PlaybackQueue.java:191-192).
4. The loop takes one item, injects the file into the call's stream, then runs the finish delegate after playback completes (PlaybackQueue.java:224-239). So the delegate fires after the sound, not when queued.
5. `stopAtNextPlayback` clears pending items, sets the stop flag, and interrupts the take (PlaybackQueue.java:206-211). An interrupt during `take` is swallowed and the loop re-checks the flag (PlaybackQueue.java:242-245, 219).
6. Playback errors are caught and logged with the call context; the thread survives and continues (PlaybackQueue.java:246-257).
7. `hashCode` mixes all three fields while `equals` compares filename only (PlaybackQueue.java:141-145 vs 119-139). The two are inconsistent, but nothing puts `PlaybackData` in a hash collection, so it is inert.
8. Nothing synchronizes queueNext against thread start: items queued before `start()` (SoundNotificationManager.java:292, 296) sit in the queue and play once the thread begins.

## Rust design

One `tokio::task` per session with a bounded `mpsc::channel(100)` replaces the thread and the fair blocking queue (facts 1, 3). The command enum is `Play { file: SoundFile, call: CallHandle }` plus `Stop`. The join/left dedup of fact 2 becomes a small `HashSet<String>` of pending filenames in the player task state (insert on accept, remove on play), which also removes the O(n) `contains` scan upstream does on every enqueue.

The drop-when-full policy is behavior: use `try_send` and log-and-drop on `Full` (fact 3). `Stop` drains the channel (fact 5). The finish delegate becomes an awaited `oneshot` or a callback message after the inject completes (fact 4). Injection itself maps to writing the decoded file's frames into the SIP leg's audio source, defined in the `SoundNotificationManager` record.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| HashSet-based dedup instead of linear queue scan | O(1) enqueue on the signaling thread | low | Checklist item 1/5: upstream scans up to 100 entries per enqueue on the caller's thread (fact 2); at join storms of 10x participants this runs per member event |

Checklist (docs/10#5): 1. allocations: one `PlaybackData` per sound; sounds are rare. 2. copies: filename string copies twice; fold to one `&'static str` constant. 3. locks: the fair blocking queue lock moves into the actor; the caller is the XMPP callback thread upstream, and fairness is unnecessary. 4. syscalls: none here. 5. at 10x: the linear dedup scan and unfair-thread wakeups are the only costs; both are small. 6. techniques: none from docs/10 sections 2-4; this is not a packet path.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test covers this class. Port-level tests: join dedup while a join is pending (fact 2), drop-on-full keeps caller thread unblocked (fact 3), delegate fires after playback not on enqueue (fact 4), stop drains (fact 5). No fixture file needed; behavior is observable through unit tests with a mock audio sink.

## Open questions

1. Whether `stopAtNextPlayback`'s interrupt can cut a file mid-playback upstream: `injectSoundFile` runs synchronously on the queue thread and `interrupt` targets the same thread, so a mid-file cut is possible if the inject path blocks (PlaybackQueue.java:206-211, 224-232). Confirm against `injectSoundFileInStream` (SoundNotificationManager.java:352) when porting the audio sink. blocked: not answerable from the corpus; needs port-time verification

## 