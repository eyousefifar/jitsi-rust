---
id: lib-jitsi-meet:modules/qualitycontrol/ReceiveAudioController.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/ReceiveAudioController.ts
lang: ts
loc: 138
kind: source
priority: 2
target: client
subsystem: client.quality
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["ReceiverAudioSubscription"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/qualitycontrol/QualityController.ts]]"
  - "[[lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
---
## Purpose

`ReceiverAudioController` produces the receiver audio subscription message that tells the bridge which audio to forward: an `all` mode plus `include`/`exclude` source-name lists (lib-jitsi-meet:modules/qualitycontrol/ReceiveAudioController.ts:20-24, 55-70).

## In the system

Owned by `JitsiConference`; sends through `RTC.sendReceiverAudioSubscriptionMessage` onto the bridge channel.

## Behavior notes

1. Default subscription is `all: true` with empty lists (lib-jitsi-meet:modules/qualitycontrol/ReceiveAudioController.ts:41-52).
2. Global mute of remote audio flips `all` to false without touching the lists; per-source include/exclude adjustments edit the lists around the mode (lib-jitsi-meet:modules/qualitycontrol/ReceiveAudioController.ts:72-84).
3. `resendSubscription` re-sends the current state, used on bridge channel reconnect so the bridge restores the subscription (lib-jitsi-meet:modules/qualitycontrol/ReceiveAudioController.ts:86-90).
4. The message shape is `{all, exclude[], include[]}` per the `IReceiverAudioSubscriptionMessage` interface (lib-jitsi-meet:service/RTC/ReceiverAudioSubscription.ts).

## Rust design

No port. Behavior reference for the `bridge` crate's audio-forwarding filter: this is the client-side producer of the subscription message. Conformance tests assert the bridge honors `all/exclude/include` exactly.

## Performance opportunities

None applies. One message per user mute action or reconnect (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream unit test. Fixture: a receiver-audio-subscription JSON capture for the bridge conformance suite. Not required by this record alone.

## Open questions

none
