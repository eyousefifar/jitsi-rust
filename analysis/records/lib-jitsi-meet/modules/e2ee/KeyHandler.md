---
id: lib-jitsi-meet:modules/e2ee/KeyHandler.js
repo: lib-jitsi-meet
path: modules/e2ee/KeyHandler.js
lang: js
loc: 172
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: medium
requirements: [R-cl-001, R-cl-003]
touchpoints: ["jitsi-participant-metadata presence"]
rust_crates: [nitro-modules]
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/E2EEncryption.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEvents.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/E2EEContext.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/ExternallyManagedKeyHandler.js]]"
---
## Purpose

`KeyHandler` is the abstract base that binds the E2EE context to conference and media session events. It wires sender and receiver transforms, writes the `e2ee.enabled` presence property, and sequences the enable transition (lib-jitsi-meet:modules/e2ee/KeyHandler.js:16-49).

## In the system

`E2EEncryption` constructs `ManagedKeyHandler` or `ExternallyManagedKeyHandler`; both call this constructor (lib-jitsi-meet:modules/e2ee/E2EEncryption.js:20-24). `JitsiConference.setEnabled` reaches `_setEnabled` through the subclass (JitsiConference.ts:5046). Event sources: `JitsiConferenceEvents._MEDIA_SESSION_STARTED`, `TRACK_ADDED`, `TRACK_MUTE_CHANGED`, and `RTCEvents.REMOTE_TRACK_ADDED` (KeyHandler.js:37-48).

## Behavior notes

1. State: `enabled`, `_enabling` (Deferred), `_firstEnable`, plus the `E2EEContext` instance (KeyHandler.js:26-30).
2. `setEnabled` serializes concurrent transitions: it awaits a pending `_enabling` Deferred and returns when the value is unchanged (KeyHandler.js:66-71).
3. Enable writes `e2ee.enabled` to presence before other work so peers can start sessions early (KeyHandler.js:77-79). The property name on the wire is `jitsi_participant_e2ee.enabled` (JitsiConference.ts:4622, 4639; ChatRoom.ts:1185-1188).
4. The first enable restarts all media sessions (`_restartMediaSessions`) so senders and receivers exist with insertable streams on. Later toggles skip the restart (KeyHandler.js:83-88; JitsiConference.ts:941).
5. Disable does not restart media sessions; the transform stays attached and passes frames through (KeyHandler.js:83-85; Context.ts:299-302, 374-377).
6. Sender setup runs on local track add, media session start, and video unmute on browsers that mute by stream removal. Receiver setup runs on remote track add. All look up the sender or receiver by track in the peer connection (KeyHandler.js:100-171).
7. Setup guards on `!this.enabled && !this._firstEnable`, so transforms attach after the first enable even if E2EE is later off (KeyHandler.js:125-127, 146-148).
8. New peer connections get `encodedInsertableStreams = true` in the PC config when E2EE is enabled. The conference passes `enableInsertableStreams: this.isE2EEEnabled()` at session creation (lib-jitsi-meet:modules/RTC/RTC.js:379-381; JitsiConference.ts:1332, 1673, 2090).

## Rust design

No port. Server-relevant contract: E2EE state changes are presence-driven only. The XMPP crate must relay `jitsi_participant_e2ee.enabled` presence children verbatim (R-xs-010, R-xs-024). A Rust headless client would mirror the state machine: `struct KeyHandler { enabled: bool, first_enable: bool, enabling: Option<...> }` with facts 2 to 5 as transition rules.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Look up senders and receivers once per track id and cache, instead of scanning the peer connection per event (KeyHandler.js:129, 151) | Removes redundant PC scans on track churn | low | Checklist item 1: these scans run per track event, not per frame; the win is small but the change is wire-invisible. |

No per-frame code lives here. What breaks first at 10x scale: nothing; event counts scale with participants, not frames.

## Tests and fixtures

No dedicated upstream test. Behavior is covered indirectly by conference specs (unverified). Fixture: a presence sequence with `jitsi_participant_e2ee.enabled` set and cleared, in the `muc/` fixture set, so the focus and xmpp crates can test relay and storage.

## Open questions

1. `_restartMediaSessions` on first enable tears down and rebuilds Jingle sessions. Confirm the focus tolerates the re-invite burst when several participants enable E2EE at once. Resolve with the jicofo session record. resolved: see analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.md (corpus complete)
