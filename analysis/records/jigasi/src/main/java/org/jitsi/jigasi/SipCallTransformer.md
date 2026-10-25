---
id: jigasi:src/main/java/org/jitsi/jigasi/SipCallTransformer.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/SipCallTransformer.java
lang: java
loc: 279
kind: source
priority: 1
target: sip
subsystem: sip.media
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: [tokio, bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SsrcRewriter.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
---
## Purpose

Per-SIP-peer media transformer. It records seen SSRCs in both directions, strips outgoing RTCP BYEs for SSRCs the peer never sent, mutes the SIP-to-web direction by dropping 999 of every 1000 packets, and injects comfort-noise RTP to hold the NAT hole open when the web side goes quiet (SipCallTransformer.java:31-38, 118-140, 174-275).

## In the system

`SipGatewaySession.addSipCallTransformer` constructs it on the SIP peer's audio stream, only in translator mode, and stores it as `callTransformer` (SipGatewaySession.java:1272-1287); `dispose` unregisters the keepalive runnable on call teardown (SipGatewaySession.java:722-725). `SipGatewaySession.mute` forwards to `callTransformer.mute` (SipGatewaySession.java:1203-1205). The class doc names the trigger: an all-muted web conference stops sending media, and some SIP providers then drop the stream (36-38, 209-217).

## Behavior notes

1. `transform` (outgoing) stamps `lastOutgoingActivity` and adds the SSRC to `seenSSRCs`; `reverseTransform` (incoming) does the same, so the set collects both directions' SSRCs (SipCallTransformer.java:118-140).
2. Mute drops incoming packets unless `packetsCounter % 1000 == 0`; one keepalive packet per 1000 keeps provider-side state alive (SipCallTransformer.java:130-137).
3. The RTCP transformer walks each compound packet with `RTCPIterator` and removes type-203 (BYE) blocks whose SSRC was never seen; an emptied packet is dropped (SipCallTransformer.java:183-206).
4. The keepalive runnable runs on a shared static `RecurringRunnableExecutor`, period 15 s (SipCallTransformer.java:59-66, SipCallTransformer.java:101). After 20 s with no outgoing RTP or RTCP it injects three comfort-noise packets, payload type 13, one RTP header plus one byte, timestamp stepping 160 (SipCallTransformer.java:242-271). Initial timestamp and sequence come from `Random` (SipCallTransformer.java:224-229).
5. `dispose` is required per instance; the static executor otherwise holds the runnable forever (SipCallTransformer.java:107-110). Upstream leaks it if the session never calls dispose.
6. Exceptions in the keepalive pass are swallowed (SipCallTransformer.java:273-274).

## Rust design

Two halves in `crates/sip/src/media`:

- `struct SipCallFilter`: the per-packet path. `seenSSRCs` becomes a fixed inline set (2-4 `u32` slots, no heap) behind an atomic or owned by the stream task; per-packet cost is a compare-and-insert, no lock. Mute becomes a `bool`/`AtomicBool` plus counter, same 1-in-1000 rule (fact 2).
- Keepalive becomes a `tokio::time::interval(15 s)` task per stream with a `CancellationToken` tied to stream drop, replacing the static executor and fixing the leak in fact 5 (docs/09#3.2: timers as tasks, not shared executor threads). It awaits the stream's inject path; swallow-and-log errors (fact 6) but log them.

Wire behavior identical: PT 13, 12-byte header + 1 byte, ts step 160, 3 packets (fact 4). The random start ts/seq stay random per stream.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the synchronized `HashSet` add with an inline small set owned by the stream task | Removes one lock acquire plus one boxed set lookup per packet, both directions | low | Checklist item 3: upstream takes the monitor on every packet (fact 1); the set holds 1-2 entries in practice |
| Fold the two `System.currentTimeMillis` calls per packet into one timestamp sampled per read batch | Two clock reads per packet become one per batch | low | Checklist item 4: clock reads are the only per-item syscall-ish cost here (facts 1, 3); batching them cannot change behavior since the threshold is 20 s |

Checklist (docs/10#5): 1. allocations: upstream allocates nothing per packet (in-place); Rust keeps zero. 2. copies: zero, transform returns the same buffer. 3. locks: one monitor per packet upstream (fact 1), removed above. 4. syscalls: none; injection sockets live in the stream. 5. at 10x (10 streams): the static single-thread executor serializes all keepalive checks (fact 4); per-stream timer tasks remove that choke point. 6. technique: per-stream timer task and inline set (docs/09#3.2).

## Tests and fixtures

No upstream unit test. Port-level tests: BYE filter drops unseen SSRC and passes seen SSRC (fact 3); mute passes exactly every 1000th packet (fact 2); keepalive fires three PT-13 packets after simulated 20 s silence and resets the timer (fact 4). Fixture: `rtp/` audio packet plus one compound RTCP with a BYE block, reused from the bridge RTP fixtures.

## Open questions

1. The exact mute trigger chain (who calls `SipGatewaySession.mute` and when, relative to `AudioModeration`) is only partially visible from this file (SipGatewaySession.java:1197-1205); confirm in the `SipGatewaySession` record before porting the mute state machine. blocked: not answerable from the corpus; needs port-time verification

## 