---
id: lib-jitsi-meet:modules/xmpp/FileSharing.ts
repo: lib-jitsi-meet
path: modules/xmpp/FileSharing.ts
lang: ts
loc: 168
kind: source
priority: 0
target: client
subsystem: client.xmpp.filesharing
status: done
decision: adapt
risk: low
requirements: [R-xs-023, R-cl-001]
touchpoints: ["file-sharing message element", "json-message (http://jitsi.org/jitmeet)", "disco#info identity type=file-sharing"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/filesharing/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua]]"
---

## Purpose

Thin client helper for the file-sharing component. It sends `add`/`remove` notifications with file metadata as JSON text inside a `<file-sharing/>` message element, and re-emits component events (`add`, `remove`, `list`) as XMPP events on the room emitter (modules/xmpp/FileSharing.ts:63-168). Behavior reference; port target is the server component [mod_filesharing_component.lua (`reference/jitsi-meet/resources/prosody-plugins/mod_filesharing_component.lua`, no record yet).

## In the system

`ChatRoom` constructs exactly one instance (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:399) and disposes it on leave (ChatRoom.ts:2722). `JitsiConference` exposes it via `getFileSharing()` (lib-jitsi-meet:JitsiConference.ts:5401-5402). Component discovery uses disco identity type `file-sharing` (FileSharing.ts:6, 92-94; lib-jitsi-meet:modules/xmpp/xmpp.ts:717-719). Inbound flow: `XMPP._onPrivateMessage` emits `FILE_SHARING_EVENT` when a `json-message` payload has `mucType === 'file-sharing'` (lib-jitsi-meet:modules/xmpp/xmpp.ts:552-566).

## Behavior notes

1. Outgoing wire form: `<message to="{component}"><file-sharing type="add|remove" xmlns="http://jitsi.org/jitmeet">{optional JSON metadata as text}</file-sharing></message>` (FileSharing.ts:109-144). `add` carries the full `IFileMetadata` JSON as element text; `remove` carries only `fileId` as an attribute and no content (FileSharing.ts:110-115, 123-129).
2. `IFileMetadata` fields: `fileId`, `fileName`, `fileSize`, `fileType` (extension), `timestamp` are client-supplied; `authorParticipantId`, `authorParticipantJid`, `authorParticipantName`, `conferenceFullName` are backend-stamped (FileSharing.ts:8-58).
3. There is no fetch/download command here: clients get file locations from the component's messages, not through this helper (FileSharing.ts has no other senders, 109-144).
4. Inbound payload is JSON with an `event` field: `add` → `FILE_SHARING_FILE_ADDED(payload.file)`, `remove` → `FILE_SHARING_FILE_REMOVED(payload.fileId)`, `list` → `FILE_SHARING_FILES_RECEIVED(payload.files)` (FileSharing.ts:151-167). `list` is the initial catalog after join.
5. Unlike the AV-moderation and breakout helpers, there is no moderator gate in the client; authorization is fully server-side (FileSharing.ts:109-130, unverified server behavior until the plugin record).
6. No acknowledgments: both directions are plain messages (FileSharing.ts:139-144), so a lost stanza means a stale local list until the next `list`.

## Rust design

No port. Server contract for `crates/xmpp` (R-xs-023): accept `<file-sharing/>` messages on the component address, validate the sender, stamp author and conference fields, broadcast `add`/`remove` and answer with `list` as `json-message` payloads with `mucType: file-sharing`. Mirror type for tooling: `struct FileMetadata { file_id: String, file_name: String, file_size: u64, file_type: String, timestamp: u64, author: Option<Author> }` matching fact 2; keep JSON field names byte-exact for wire compatibility.

## Performance opportunities

none applies. Traffic is per file operation, the lowest-rate channel in the room. Checklist (docs/10-performance-playbook.md#5): one `JSON.stringify` per `add` (FileSharing.ts:141), no locks or syscalls; nothing scales with participants.

## Tests and fixtures

Behavior reference, nothing ported. Fixture set `muc/filesharing/`: a captured `add` message with full metadata, an `event: list` json-message with two files, and the component's disco#info identity of type `file-sharing` (docs/08-file-analysis-system.md#8).

## Open questions

1. Where does the component store file bytes and what URL does `payload.file` carry (external object store vs prosody-hosted)? Resolves with the `mod_filesharing_component.lua` record; it decides whether `crates/xmpp` needs an object-store client.
