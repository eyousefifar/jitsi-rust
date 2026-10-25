---
id: lib-jitsi-meet:JitsiAudioTranslationErrors.ts
repo: lib-jitsi-meet
path: JitsiAudioTranslationErrors.ts
lang: ts
loc: 31
kind: source
priority: 2
target: client
subsystem: client.connection
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["audio-translation XMPP error conditions"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiAudioTranslationErrors` is the enum of error conditions the audio-translation component returns when it rejects a translation request. The enum values are raw XMPP error condition strings (lib-jitsi-meet:JitsiAudioTranslationErrors.ts:1-5).

## In the system

Pure data. `JitsiMeetJS` re-exports it under `errors.audioTranslation` (lib-jitsi-meet:JitsiMeetJS.ts:338). The server-side audio-translation component is the producer; the client is the consumer.

## Behavior notes

1. Values are XMPP stanza error conditions, not `conference.*` prefixed strings: `bad-request`, `forbidden`, `item-not-found`, `policy-violation`, plus a synthetic `unknown` (lib-jitsi-meet:JitsiAudioTranslationErrors.ts:10, 15, 20, 25, 30).
2. `SUBSCRIPTION_LIMIT_REACHED` maps to the XMPP condition `policy-violation`, so a server that rejects with `policy-violation` silently means "per-receiver subscription limit reached" (lib-jitsi-meet:JitsiAudioTranslationErrors.ts:23-25).
3. `SPEAKER_UNAVAILABLE` is `item-not-found`, the same condition Prosody also uses for expired BOSH sessions in the connection-error family (lib-jitsi-meet:JitsiAudioTranslationErrors.ts:18-20).

## Rust design

No port. Client behavior reference. If the `xmpp` crate or a future server component implements audio translation, it must reply with exactly these conditions inside the component's error IQs; the mapping table above is the contract.

## Performance opportunities

None applies. The file holds five constant strings. There is no data path and no allocation (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

No upstream unit test targets this enum alone. Add each condition string to the component-error fixtures if the audio-translation IQ protocol is ever ported. No new fixture set is required by this file.

## Open questions

1. Which IQ namespace the audio-translation component uses for requests and replies. This file does not name it; resolve by grepping the jitsi-meet prosody-plugins tree for `policy-violation` translation handlers. resolved: the component's element is <audio-translation> (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:77) and errors reply as message error type='error' condition policy-violation (:269)
