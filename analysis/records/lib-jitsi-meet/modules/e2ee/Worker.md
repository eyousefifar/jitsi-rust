---
id: lib-jitsi-meet:modules/e2ee/Worker.ts
repo: lib-jitsi-meet
path: modules/e2ee/Worker.ts
lang: ts
loc: 153
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: low
requirements: [R-cl-001, R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/e2ee/E2EEContext.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/Context.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/Worker.spec.ts]]"
---
## Purpose

The E2EE worker script runs all `Context` instances off the main thread. It maps participant ids to contexts, pipes encoded-frame streams through the right transform, and applies global state such as the enabled flag (lib-jitsi-meet:modules/e2ee/Worker.ts:1-11).

## In the system

`E2EEContext` starts this worker and posts control messages to it (lib-jitsi-meet:modules/e2ee/E2EEContext.js:54-61). Frames reach it two ways: transferred streams via `onmessage` with operation `encode` or `decode` (Worker.ts:101-110), or `RTCRtpScriptTransform` via `onrtctransform` with the same options object (Worker.ts:145-153; E2EEContext.js:101-117).

## Behavior notes

1. State: `contexts: Map<participantId, Context>`, one optional `sharedContext`, and a global `enabled` flag (Worker.ts:7-11).
2. `getParticipantContext` returns `sharedContext` for every id in shared-key mode; otherwise it lazily creates a per-participant `Context` and applies the current enabled flag (Worker.ts:19-32).
3. `handleTransform` builds a `TransformStream` whose transform is `encodeFunction` or `decodeFunction` bound to the context, then pipes `readable -> transform -> writable` (Worker.ts:42-60).
4. Message operations: `initialize` (create shared context when `sharedKey` is set), `encode` or `decode` (attach streams), `setEnabled` (flag plus all contexts), `setKey` (per participant or shared), `cleanup` (delete one context), `cleanupAll` (clear the map) (Worker.ts:91-142).
5. `setKey` without a participant id is an error unless a shared context exists; `keyIndex` is mandatory (Worker.ts:115-121).
6. In shared-key mode the app-imported key object passes through as-is; in per-participant mode the raw `ArrayBuffer` is wrapped in a `Uint8Array` (Worker.ts:124-126).
7. Message validation throws on missing `readableStream`, `writableStream`, or `participantId`; a throw inside `onmessage` leaves the affected transform unattached (Worker.ts:104-106).
8. The worker holds the only crypto state; the main thread never touches keys (Worker.ts:7-9, 24-31).

## Rust design

No port. The message schema (fact 4) is the contract a Rust mirror must keep if we ever run the frame pipeline in a native thread pool for our own apps (docs/05 section 5, [R-cl-003]). A native equivalent is one registry `HashMap<String, FrameContext>` behind a worker thread with the same seven operations.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Per-participant `Context` already isolates contention; nothing to change. Candidate: spawn one transform queue per participant instead of the shared worker message loop | Removes head-of-line blocking across participants under load | medium | Checklist item 3: one worker serializes all frame processing; a slow decrypt for one peer delays others. Keep order per participant. |

Checklist items 1, 2, 4, 5: allocation and copies are owned by `Context` (see its record). What breaks first at 10x scale: the single worker thread saturates before the main thread does.

## Tests and fixtures

Upstream reference test: `Worker.spec.ts` (lib-jitsi-meet:modules/e2ee/Worker.spec.ts, worklist priority 2). No wire fixtures needed; the surface is in-process.

## Open questions

1. `RTCTransformEvent` support is probed at script load (Worker.ts:145). Confirm Safari and Firefox coverage claims against caniuse when we test E2EE on web targets. Marked unverified. blocked: caniuse verification at web E2EE testing time
