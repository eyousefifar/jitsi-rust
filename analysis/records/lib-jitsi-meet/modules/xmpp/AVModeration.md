---
id: lib-jitsi-meet:modules/xmpp/AVModeration.ts
repo: lib-jitsi-meet
path: modules/xmpp/AVModeration.ts
lang: ts
loc: 209
kind: source
priority: 0
target: client
subsystem: client.xmpp.moderation
status: done
decision: adapt
risk: low
requirements: [R-xs-022, R-cl-001]
touchpoints: ["av_moderation message element", "json-message (http://jitsi.org/jitmeet)", "disco#info identity type=av_moderation"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/av-moderation/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java]]"
---

## Purpose

Client-side state and command sender for AV moderation. It keeps the enabled flag and whitelist per media type, sends moderator commands (`enable`, `approve`, `reject`) as `<message><av_moderation/></message>` stanzas to the moderation component, and diffs incoming whitelist updates into per-participant approve/reject events (modules/xmpp/AVModeration.ts:30-208). Behavior reference only (analysis/ANCHOR.md); the port target is the server component [mod_av_moderation_component.lua (`reference/jitsi-meet/resources/prosody-plugins/mod_av_moderation_component.lua`, no record yet).

## In the system

`ChatRoom` constructs exactly one instance per main room (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:319, 397) and disposes it on leave (ChatRoom.ts:2720). `JitsiConference` reaches it through `ChatRoom.getAVModeration()` for the public API (lib-jitsi-meet:JitsiConference.ts:5301-5379). Inbound flow: `XMPP._onPrivateMessage` parses a `json-message` child with xmlns `http://jitsi.org/jitmeet` from a known component address and emits `AV_MODERATION_RECEIVED` when `mucType === 'av_moderation'` (lib-jitsi-meet:modules/xmpp/xmpp.ts:552-562); the constructor subscribes to that event (AVModeration.ts:59). `JitsiConferenceEventManager` re-emits the four XMPP events as public conference events (lib-jitsi-meet:JitsiConferenceEventManager.ts:713-749).

## Behavior notes

1. Support is decided purely by component discovery: `isSupported()` returns true only when `xmpp.avModerationComponentAddress` is set, which happens when disco#info returns an identity of type `av_moderation` (AVModeration.ts:74-76; lib-jitsi-meet:modules/xmpp/xmpp.ts:642-644).
2. `enable(state, mediaType)` is moderator-only and silently no-ops otherwise (error log, AVModeration.ts:82-87). It deduplicates against local state: same state sends nothing (AVModeration.ts:89-93).
3. Command wire form: `<message to="{component}"><av_moderation enable="{bool}" mediaType="{audio|desktop|video}"/></message>` for enable; approve uses attribute `jidToWhitelist`, reject uses `jidToBlacklist`, both with `mediaType` (AVModeration.ts:96-103, 118-125, 140-147). Commands are plain messages, not IQs, so no ack exists.
4. Inbound payload is a JSON object with fields `actor, approved, enabled, mediaType, removed, whitelists` (AVModeration.ts:18-25). The schema lives in the prosody component; the client trusts it.
5. Whitelist updates are full-list diffs. The client computes removed or added jids against its stored list, emits `AV_MODERATION_PARTICIPANT_REJECTED` or `..._APPROVED` per changed jid, then replaces the stored list wholesale (AVModeration.ts:176-198). This means the component must send the complete whitelist, not deltas.
6. A whitelist message for an unknown media type is dropped with an error log (AVModeration.ts:171-175).
7. Non-whitelist messages: `enabled !== undefined` and different from local state emits `AV_MODERATION_CHANGED` with the actor; `removed` alone emits `AV_MODERATION_REJECTED` for the local user; `approved` alone emits `AV_MODERATION_APPROVED` (AVModeration.ts:199-207). Repeated `enabled` values are swallowed (no event).
8. Media type set is `{audio, desktop, video}` from `MediaType`; `application` is never used here (AVModeration.ts:48-52; lib-jitsi-meet:service/RTC/MediaType.ts:6-21).
9. Outgoing `approve`/`reject` address the participant's MUC jid as a string attribute value (AVModeration.ts:121, 143; callers pass `participant.getJid()`, lib-jitsi-meet:JitsiConference.ts:5354, 5379).

## Rust design

No port. This is a client behavior contract for `crates/xmpp` (R-xs-022). What the server must satisfy: accept plain messages with `<av_moderation/>` from moderators only, key state by media type, broadcast the full whitelist per media type as `json-message` payloads, and write `startMutedMetadata` back through the focus (docs/03-control-plane.md#2.2 component `avmoderation.<domain>`, docs/03-control-plane.md:104). For our own headless test client (if built later): mirror as `struct AvModeration { enabled: [bool; 3], whitelists: [BTreeSet<String>; 3] }` keyed by `MediaType` enum with the diff logic of facts 5-7 as a pure function over `IMessageObject`.

## Performance opportunities

none applies. The class runs per user action and per moderation message, not per packet or per stanza burst. Checklist (docs/10-performance-playbook.md#5): allocations are per-event and small (two array filters per whitelist message, AVModeration.ts:178-185); no locks, no syscalls, no media bytes. At 10x room size the whitelist diff is O(n) per message, which is negligible. Server-side fan-out cost is owned by the prosody plugin record.

## Tests and fixtures

Behavior reference, nothing ported. Upstream has no dedicated AVModeration spec (unverified; none found by grep). The gating fixture is server-side: a captured `json-message` `av_moderation` payload with `whitelists` for two media types, plus the component's disco#info identity, consumed by `crates/xmpp` conformance tests and the `muc/av-moderation/` fixture set (docs/08-file-analysis-system.md#8).

## Open questions

1. Does the component ever send per-jid approve without a full whitelist list (the `approved`/`removed` self-directed variants at AVModeration.ts:203-206)? Reading `mod_av_moderation_component.lua` resolves this; needed before freezing the `crates/xmpp` message schema.
2. Whether `enable` is idempotent server-side when the client's dedup (fact 2) misses after a reconnect that resets local state. Resolved by the component's record.
