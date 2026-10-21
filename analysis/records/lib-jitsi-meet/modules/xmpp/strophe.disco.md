---
id: lib-jitsi-meet:modules/xmpp/strophe.disco.js
repo: lib-jitsi-meet
path: modules/xmpp/strophe.disco.js
lang: js
loc: 252
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: medium
requirements: [R-xs-004]
touchpoints: ["disco#info@http://jabber.org/protocol/disco#info", "disco#items@http://jabber.org/protocol/disco#items", "XEP-0115 entity capabilities"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/disco-info.xml"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/Caps.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
---

## Purpose

The Strophe `disco` connection plugin. It answers incoming `disco#info` and `disco#items` GETs from the client's own identity/feature/item lists, and sends outgoing `info`/`items` queries on behalf of the app (lib-jitsi-meet:modules/xmpp/strophe.disco.js:6-28, 124-167).

## In the system

Registered as the `disco` connection plugin at module load; `XmppConnection.disco` just exposes `this._stropheConn.disco` (lib-jitsi-meet:modules/xmpp/XmppConnection.ts:264-266). `Caps` is the main consumer: it registers features and identities through `addFeature`/`addIdentity`, computes the XEP-0115 `ver` from `disco._identities`/`_features`, and resolves remote caps with `disco.info(jid, node, ...)` (lib-jitsi-meet:modules/xmpp/Caps.ts:116-141, 179, 236, 268).

## Behavior notes

1. `init` registers two handlers: disco#info GET and disco#items GET (strophe.disco.js:25-27).
2. `addIdentity` deduplicates on the (category, type, name, lang) tuple; `addFeature` and `removeFeature` do linear scans of the feature list; `addItem` requires a callback when a node is set (strophe.disco.js:40-115).
3. `info`/`items` send `iq type='get'` with `from` set to the full JID and an optional `node` attribute; errors pass through `handleStropheError` before the caller's errback (strophe.disco.js:124-167).
4. `_onDiscoInfo` echoes the request's `id` and `from`, then replies with all registered `<identity>` and `<feature var>` children (strophe.disco.js:184-213). It does not implement XEP-0115 node-specific replies — the same full list is returned regardless of node (strophe.disco.js:189-196), and no caps `ver`/`hash` attributes are included here.
5. `_onDiscoItems` with a `node` attribute delegates to the matching item's callback, else lists all items (strophe.disco.js:217-251).
6. Handlers return `true`, keeping the handlers registered for the connection lifetime (strophe.disco.js:212, 250).

## Rust design

No port. This is the client-side disco responder, a behavior reference for `crates/xmpp` [R-xs-004]:

1. The server-side MUC/component disco answer must include the client-expected namespaces. What matters for parity: the focus and components answer disco with their feature set, and clients probe it (lobby support at xmpp.ts:663 is decided from a disco feature).
2. The Rust mirror for a headless test client keeps the same four collections and echoes id/from exactly (fact 4), because jicofo's ConferenceIqHandler and the MUC components route replies by those.
3. Client caps `ver` computation stays in [lib-jitsi-meet:modules/xmpp/Caps.ts]; this plugin only supplies the raw lists.

## Performance opportunities

None applies. Handler work is O(identities + features) per incoming disco GET; clients receive few of these.

## Tests and fixtures

Upstream reference tests: none found for this file (unverified). Fixture: a disco#info GET from a stock component and the client's result reply, stored as `xmpp/disco-info.xml`, to pin `crates/xmpp` disco responder shape.

## Open questions

1. Whether any stock server component depends on the client's disco `node` echo (fact 4) — the reply ignores node-specific content. Resolve by checking Prosody `mod_disco` and `mod_capabilities` behavior in `reference/prosody`.
