---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ResumableStreamRewriterTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ResumableStreamRewriterTest.kt
lang: kt
loc: 277
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]"
---

## Purpose

Acceptance test for `ResumableStreamRewriter.rewriteSequenceNumber(accept, seq)`: the sequence-number delta applied when a remote receiver resumes a stream, across retransmissions, drops, reordering, and wraparound, with and without gap history.

## In the system

Tests `ResumableStreamRewriter` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]). Drives three scripted traces against `seqnumDelta`, `highestSequenceNumberSent`, the rewritten return value, and `gapsLeft`.

## Behavior notes

1. No-history trace: initial state is delta 0, highest sent -1; retransmission of the highest is idempotent; dropping an in-order packet bumps delta by 1 while drops below the highest change nothing; accepting 0xffff after a drop rewrites to 0xffff-1 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ResumableStreamRewriterTest.kt:26-123).
2. Wraparound: dropping through 0xffff makes the delta wrap back to 0 at the next accepted 0, and a retransmission of the old 0xffff still rewrites to 0xffff (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ResumableStreamRewriterTest.kt:104-123).
3. Reordering trace with history: accepted 0xffff-4 rewrites to 0xffff-3 (gap insert), accepted 3 rewrites to 0 after a 2-drop gap, then accepting the missing 0 rewrites to 0xffff — history replays fills; `gapsLeft` counts open gaps and a repeated drop does not double-count (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ResumableStreamRewriterTest.kt:195-262).
4. Rolling forward through a full gap shifts the delta by the gap size (`ret == seq - 3` for seq 5..1005), and an accepted packet older than the wraparound still maps consistently (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ResumableStreamRewriterTest.kt:263-274).

## Rust design

Port as `crates/bridge::rtp::resumable_stream_rewriter::tests`. Encode the three traces as `(accept, seq, expected_rewrite, expected_delta)` tables and run them as loops — the script structure transcribes directly. The 0xffff-step loop stays a loop.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::rtp::resumable_stream_rewriter::tests`. Risk medium: the reorder-with-history trace is subtle; port all three traces, not a subset. No fixtures.

## Open questions

none
