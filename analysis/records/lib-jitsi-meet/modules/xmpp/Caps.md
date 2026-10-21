---
id: lib-jitsi-meet:modules/xmpp/Caps.ts
repo: lib-jitsi-meet
path: modules/xmpp/Caps.ts
lang: ts
loc: 287
kind: source
priority: 0
target: client
subsystem: client.xmpp.caps
status: done
decision: adapt
risk: low
requirements: [R-xs-004, R-fc-002, R-cl-001]
touchpoints: ["XEP-0115 caps <c/> presence element", "disco#info (XEP-0030)", "features presence element"]
rust_crates: [sha1]
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/caps/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/sha1.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.disco.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"

---

## Purpose

XEP-0115 entity capabilities for the client (modules/xmpp/Caps.ts:84-287). It computes the `ver` hash from the local disco identities and features, injects a `<c/>` element into every MUC room presence, publishes externally-added features inline in presence to spare other clients a disco query, and wraps disco#info queries for other modules. Behavior reference: `crates/xmpp` must relay these elements untouched and `crates/focus` consumes them like the focus does.

## In the system

`XMPP` constructs one instance per connection with node `https://jitsi.org/jitsi-meet` (lib-jitsi-meet:modules/xmpp/xmpp.ts:405) and registers the client feature set through `addFeature` at connect time (xmpp.ts:464-512). The application adds features via `JitsiConnection.addFeature/removeFeature` with `external: true` (lib-jitsi-meet:JitsiConnection.ts:217-229). Caps learns rooms from the emuc plugin events `EMUC_ROOM_ADDED`/`EMUC_ROOM_REMOVED` and retro-adds existing rooms (Caps.ts:116-124). It reads identities/features from `connection.disco` (`strophe.disco.js`, Caps.ts:102-107, 179) and writes presence through `ChatRoom.addOrReplaceInPresence` (Caps.ts:164-171; lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2266-2276). `getFeaturesAndIdentities` is used by `xmpp.ts` to probe components (`av_moderation`, breakout rooms) and the domain (lib-jitsi-meet:modules/xmpp/xmpp.ts:675, 711, 1017).

## Behavior notes

1. `ver` is the XEP-0115 verification string: identities sorted by `category,type,lang`, each rendered `category/type/lang/name<`, features sorted and each suffixed `<`, then `b64_sha1` of the concatenation (Caps.ts:13-14, 46-60). `name` participates in the hashed string but not in the sort key; `lang` is absent from parsed identities (fact 3), so it renders empty for remote results.
2. The hash is recomputed on every `addFeature`/`removeFeature`; the per-room `<c hash='sha-1' node='...' ver='...'/>` elements are refreshed on every version change (Caps.ts:163-172, 177-191, 235-247, 267-279).
3. `parseDiscoInfo` reads only `query>feature@var` and `query>identity@category,type,name`; it drops `lang` and any x-form data (Caps.ts:67-82). Consumers that need form fields read the raw response elsewhere (example: room-info fields in lib-jitsi-meet:modules/xmpp/ChatRoom.ts:687-732).
4. External features are published inline in every room presence as `<features><feature var='...'/></features>` when the set is non-empty, and removed from presence when empty (Caps.ts:112-114, 207-222). Upstream comment states the reason: avoid disco round trips by feature-checking clients (Caps.ts:112-113). Jicofo reads this form for `features_jitsi_meet` requirements (unverified; to confirm in the jicofo ChatRoom record).
5. `getFeaturesAndIdentities(jid, node)` wraps `disco.info` in a promise with a 5000 ms default timeout (Caps.ts:139-145, 255-257).
6. `submit()` re-sends a full presence for every joined room (Caps.ts:284-286); `addFeature(feature, submit=true)` triggers it.
7. The constructor fails fast when the strophe disco plugin is missing (Caps.ts:102-107) and advertises `NS.CAPS` as a disco feature of the client (Caps.ts:126-127).
8. The feature set advertised at connect encodes negotiated capabilities as plain strings, e.g. `http://jitsi.org/json-encoded-sources`, `http://jitsi.org/source-name`, `http://jitsi.org/ssrc-rewriting-1`, conditional ones for rtcgroup, opus-red, remb, tcc, rayo, e2ee (external), and visitors support (lib-jitsi-meet:modules/xmpp/xmpp.ts:464-512). Docs/04-protocol-reference.md:119 lists these as conformance strings the server must tolerate, not require.

## Rust design

No port. Server-side consequences for `crates/xmpp` and `crates/focus`: relay `<c/>` and `<features/>` presence children verbatim (R-cl-001); the focus must resolve feature strings from presence `features` or disco#info node queries exactly as jicofo does (R-fc-002, docs/03-control-plane.md:96). For a Rust headless test client: `struct Caps { node: String, features: BTreeSet<String>, identities: Vec<Identity>, external: BTreeSet<String>, rooms: HashSet<RoomJid> }` with `ver = b64(sha1(render(features, identities)))` per fact 1; the sort and string rendering must be byte-exact or peers' cache checks diverge. The `sha1` and base64 crates replace `modules/xmpp/sha1.ts`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache the rendered hash input between feature changes; regenerate `ver` lazily instead of per `addFeature` (Caps.ts:235-247 calls `_generateVersion` per feature during connect, xmpp.ts:464-512) | Removes ~20 sha-1 computations per connect on the JS thread | low | Checklist item 1: connect-time work is pure waste when the input changes again; invisible to the wire as long as `submit()` runs after the last feature. |

Checklist otherwise: no per-message path here (presence sends only on feature change and room join); no locks or syscalls. At 10x rooms, `submit()` sends one presence per room, which is inherent to MUC and matches upstream.

## Tests and fixtures

Behavior reference, nothing ported. Fixture set `muc/caps/`: a full MUC presence with `<c/>` and `<features/>` children; a disco#info result containing identities, features, and a form (to assert fact 3's drop behavior); the computed `ver` string for the stock jitsi-meet feature set as a golden value for our own client/test tooling. The focus-side consumption contract belongs to the jicofo ChatRoom record.

## Open questions

1. Which exact feature strings jicofo's client-requirements check demands at join (`features_jitsi_meet` form vs `features` presence element). Resolves with the jicofo `ChatRoom`/`MucClient` records and gates fixture content.
2. Whether any server component answers disco#info with `node` set (XEP-0115 node#ver queries) in stock deployments; the client only queries with node for component probes (fact 5 callers). Resolves by grepping the prosody plugins.
