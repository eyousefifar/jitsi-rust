---
id: lib-jitsi-meet:modules/xmpp/strophe.emuc.ts
repo: lib-jitsi-meet
path: modules/xmpp/strophe.emuc.ts
lang: ts
loc: 303
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: medium
requirements: [R-xs-010, R-xs-020, R-pr-003]
touchpoints: ["MUC user presence (http://jabber.org/protocol/muc#user)", "mute iq@http://jitsi.org/jitmeet/audio", "mute iq@http://jitsi.org/jitmeet/video", "visitors iq@jitsi:visitors", "client-requirements iq@jitsi:client-requirements"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/Caps.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIq.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/MissingFeatureExtension.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[lib-jitsi-meet:modules/version/ComponentsVersions.ts]]"
---
## Purpose

`MucConnectionPlugin` (`emuc`, the old "edge MUC" name) is the connection-level dispatcher for MUC traffic. It owns the room-JID-to-`ChatRoom` map and fans every matching presence, message, and focus IQ out to the right room (lib-jitsi-meet:modules/xmpp/strophe.emuc.ts:18-65, 73-108).

## In the system

xmpp.ts attaches it as the `emuc` connection plugin and uses `createRoom` as the single MUC entry point (lib-jitsi-meet:modules/xmpp/xmpp.ts:1210); `JitsiConference` reaches the room through it. `ChatRoom` removes itself via `emuc.doLeave` on leave and kick paths (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1520, 2744-2759). `Caps` listens to `EMUC_ROOM_ADDED`/`EMUC_ROOM_REMOVED` to track per-room disco features (lib-jitsi-meet:modules/xmpp/Caps.ts:116-123).

## Behavior notes

1. `init` registers nine global handlers: all presences, unavailable presences, presence errors, all messages, three mute IQ namespaces (`http://jitsi.org/jitmeet/audio|video|desktop`), the `jitsi:visitors` IQ, and the `jitsi:client-requirements` IQ (strophe.emuc.ts:47-64).
2. Routing is by bare JID: `this.rooms[Strophe.getBareJidFromJid(from)]`; unknown rooms swallow the stanza and return `true` so Strophe keeps the handler (strophe.emuc.ts:122-136, 200-207).
3. `createRoom` throws when the bare room JID already exists — one MUC room per jid per connection (strophe.emuc.ts:73-88). This matches the `JitsiConference` invariant (lib-jitsi-meet:JitsiConference.ts:425-432).
4. `onPresence` ignores any presence with a `type` attribute (so unavailable and error go to their own handlers) and detects status code 201 (`room created`, non-anonymous) to trigger `createNonAnonymousRoom` before `room.onPresence` (strophe.emuc.ts:114-137).
5. Mute IQs are validated only for a matching room, not for the sender; the room implementation does authorization (`room.onMute/onMuteVideo/onMuteDesktop`) (strophe.emuc.ts:196-246). Server side these come from jicofo (docs/03-control-plane.md).
6. `onVisitors` checks the IQ sender equals the full room jid, then parses `<visitors xmlns='jitsi:visitors'><promotion-response allow username>`: allow=true emits `CONNECTION_REDIRECTED(undefined, focusjid, username)`; else `VISITORS_REJECTION` (strophe.emuc.ts:253-283). This is the visitor promotion round trip that complements the `vnode` redirect in moderator.js.
7. `onClientRequirements` forwards the `jitsi:client-requirements` IQ set to the room (strophe.emuc.ts:291-302).
8. `doLeave` emits `EMUC_ROOM_REMOVED` and deletes the map entry; the ChatRoom object itself is not closed here (strophe.emuc.ts:104-108).

## Rust design

No port. Reference for `crates/xmpp` MUC behavior and the headless test client:

1. The dispatcher shape is the server-side fan-in reversed: the `crates/xmpp` MUC must address stanzas to full occupant JIDs whose bare part selects the room; clients rely on that (fact 2).
2. Server must emit status 201 only to the room creator on non-anonymous rooms (fact 4); jicofo depends on it for members-only and password setup.
3. Mute IQs must be sent from a trusted source and the client trusts the room-level check — the `crates/xmpp`/`crates/focus` side must never let an occupant spoof the focus JID (fact 5; docs/03-control-plane.md#2).
4. Visitor promotion IQ (`jitsi:visitors` with `promotion-response`) must carry `focusjid` and `username` attributes exactly as fact 6 for the redirect event to fire.
5. `R-pr-003`: unknown children inside these IQs must be ignored by both sides; the room forwards without schema checks (facts 5-7).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): routing is one object lookup per stanza (strophe.emuc.ts:122); no copies, no locks, no syscalls here. At 10x scale the cost is in `ChatRoom.onPresence` (per-occupant presence processing), not here.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the linear nine-handler registration with a single dispatcher keyed by (namespace, stanza type) (strophe.emuc.ts:47-64) | Removes up to nine handler invocations per stanza in Strophe's dispatch loop | low | Checklist item 3: every stanza walks the whole handler list; a map lookup is O(1). Wire-invisible. Client-only (Nitro xmpp-core module era, docs/10#3 C1). |

## Tests and fixtures

Upstream reference tests: none found for this file; `ChatRoom.spec.ts` covers the room layer (unverified coverage detail). Fixtures for `crates/xmpp`: a MUC presence with muc#user 201 status; focus mute IQ set in each of the three namespaces; a `jitsi:visitors` promotion-response IQ; a `jitsi:client-requirements` IQ set. Store under `muc/`.

## Open questions

1. `jitsi:client-requirements` server-side producer: not in jicofo's ConferenceIqHandler; resolve with the prosody-plugins records (likely `mod_client_requirements` or jicofo `ClientRequirementsChecker`). Needed before the `crates/xmpp` fixture is written.
