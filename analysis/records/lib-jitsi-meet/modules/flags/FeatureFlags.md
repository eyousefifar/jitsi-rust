---
id: lib-jitsi-meet:modules/flags/FeatureFlags.ts
repo: lib-jitsi-meet
path: modules/flags/FeatureFlags.ts
lang: ts
loc: 74
kind: source
priority: 2
target: client
subsystem: client.media
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["http://jitsi.org/opus-red", "urn:ietf:rfc:4588"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
  - "[[lib-jitsi-meet:modules/litemode/LiteModeContext.ts]]"
---
## Purpose

`FeatureFlags` is the singleton holding three client capability flags: `runInLiteMode`, `ssrcRewritingEnabled`, `rtpMidDemuxEnabled` (lib-jitsi-meet:modules/flags/FeatureFlags.ts:6-9, 20-28).

## In the system

`JitsiConnection` constructor initializes it from connection options so the flags are decided before any media session (lib-jitsi-meet:JitsiConnection.ts:72-73).

## Behavior notes

1. `isRtpMidDemuxSupported` requires all three: the flag, SSRC rewriting, and Chromium engine above 147. The long comment documents why: Firefox mid-demuxes video but folds remote audio onto its own m-line, orphaning the bridge's `a0` m-line; and the audio-demux wedge the feature works around exists only from Chromium 148 (lib-jitsi-meet:modules/flags/FeatureFlags.ts:30-52).
2. `isRunInLiteModeEnabled` additionally requires insertable-streams support, since lite mode drops all frames through an encoded transform (lib-jitsi-meet:modules/flags/FeatureFlags.ts:54-63).
3. SSRC rewriting has no browser gate; the flag alone controls whether the bridge may rewrite SSRCs and the client expects per-source SSRC signaling (lib-jitsi-meet:modules/flags/FeatureFlags.ts:65-71). The bridge advertises this via colibri2 `<capability>` (docs/04).

## Rust design

No port. Client behavior reference for the `bridge` crate: these three flags decide which wire behaviors a client tolerates (SSRC rewriting, sdes:mid demux, frame dropping). A Rust test client must be configurable in the same three dimensions, and the bridge must keep working with every combination.

## Performance opportunities

None applies. Three booleans set once per connection (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. Fixture: none required; the flag semantics are the content.

## Open questions

none
