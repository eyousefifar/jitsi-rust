---
id: lib-jitsi-meet:JitsiConnectionEvents.ts
repo: lib-jitsi-meet
path: JitsiConnectionEvents.ts
lang: ts
loc: 69
kind: source
priority: 2
target: client
subsystem: client.connection
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["jitsi:visitors", "BOSH", "XMPP WebSocket"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiConnectionErrors.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiConnectionEvents` is the event-name enum of a `JitsiConnection`. It defines what the XMPP layer can tell the app about the signaling connection lifecycle (lib-jitsi-meet:JitsiConnectionEvents.ts:1-60).

## In the system

Pure data. `XMPP` emits these names on its own EventEmitter; `JitsiConnection.addEventListener` subscribes on the same emitter (lib-jitsi-meet:JitsiConnection.ts:189-191). `JitsiMeetJS.joinConference` also subscribes directly (lib-jitsi-meet:JitsiMeetJS.ts:529-532). `JitsiMeetJS` re-exports the enum under `events.connection` (lib-jitsi-meet:JitsiMeetJS.ts:345).

## Behavior notes

1. Seven event names: `connectionDisconnected`, `connectionEstablished`, `connectionFailed`, `redirected`, `token_expired`, `display_name_required`, `propertiesUpdated` (lib-jitsi-meet:JitsiConnectionEvents.ts:14-59).
2. `CONNECTION_FAILED` payload is four parameters: error type, message, credentials, and an optional details object used for analytics (shard moving, suspending) (lib-jitsi-meet:JitsiConnectionEvents.ts:26-35).
3. `CONNECTION_REDIRECTED` means the connection is redirected to a visitor node; it carries the visitor topology handshake on the signaling side (lib-jitsi-meet:JitsiConnectionEvents.ts:38-41).
4. `DISPLAY_NAME_REQUIRED` exists for flows where the room (for example lobby) requires a display name supplied at join time (lib-jitsi-meet:JitsiConnectionEvents.ts:48-53).
5. `PROPERTIES_UPDATED` carries all connection properties such as shard and region (lib-jitsi-meet:JitsiConnectionEvents.ts:55-59).

## Rust design

No port. Client behavior reference. A Rust headless test client needs the same seven lifecycle signals when it drives an XMPP session, so the names and payloads define the event surface of the future `xmpp`-crate client-side test harness.

## Performance opportunities

None applies. The file holds constant strings; there is no data path and no allocation (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

Upstream reference test: `JitsiConnectionEvents.spec.ts` checks the exported constants (lib-jitsi-meet:JitsiConnectionEvents.spec.ts). No new fixtures required by this file.

## Open questions

none
