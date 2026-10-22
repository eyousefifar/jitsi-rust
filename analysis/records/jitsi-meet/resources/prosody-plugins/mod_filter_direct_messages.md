---
id: jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_filter_direct_messages.lua
lang: lua
loc: 99
kind: source
priority: 1
target: xmpp
subsystem: xmpp.filter.messages
status: done
decision: port
risk: medium
requirements: [R-xs-024, R-xs-011]
touchpoints: ["message stanza routing", "cancel/not-allowed error"]
rust_crates: [tracing]
perf_items: 1
tests_to_port: ["tests/prosody/mod_filter_direct_messages_spec.js"]
fixtures_needed: ["muc/filters/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---

## Purpose

Outbound message filter on client sessions. It rejects any message a client addresses to the JID of an account, so client messages keep to routes that rooms and components control. Allowed: no `to`, no node part (host or component), a local component host, and a host with the MUC prefix such as a visitor node (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:1-23).

## In the system

The module hooks `pre-message/bare` and `pre-message/full`, which Prosody fires on the sender's host for c2s sessions only. Component and s2s traffic bypasses it, so error replies and visitor routing stay unaffected (mod_filter_direct_messages.lua:25-31, 98-99). Group chat goes to the room JID and private messages go to occupant JIDs on MUC hosts; both pass the component or MUC-prefix checks (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1299). The MUC access rules and `mod_filter_messages.lua` cover the allowed routes.

## Behavior notes

1. A missing `to` is allowed; the message goes to the sender's own account (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:43-46).
2. A `to` with no node part is allowed: a host or a component such as `metadata.example.com` (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:48-53).
3. A `to` with a node but no host is rejected (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:55-57).
4. A destination host that Prosody currently hosts as type `component` is allowed. Each MUC component is type `component` (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:60-64).
5. A destination host with the `muc_mapper_domain_prefix` prefix (default `conference`) is allowed even when no such host exists locally. This covers visitor nodes on other servers (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:18-21, 67-71).
6. Everything else is rejected with `cancel/not-allowed` and the text `Messages to this address are not allowed`. Error stanzas get no reply (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:89-95).
7. Server admins bypass the filter. Jicofo and other internal clients are admins (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:83-87).
8. The handler returns `true` on a block, which stops the default routing (jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua:95).

## Rust design

Port as one stage of the `xmpp` crate's outbound c2s message filter chain (R-xs-024). Type: `DirectMessageFilter { muc_prefix: String, hosts: Weak<HostTable> }` with `fn check(&self, session: &Session, to: Option<&Jid>) -> FilterVerdict`. `FilterVerdict` is `Allow`, `Bypass` (admin), or `Reject(ErrorStanza)`. The host-type check (fact 4) reads the server's host table; the port stores component hosts in a `HashSet<String>`. The chain order is this filter first, then the `mod_filter_messages.lua` port, since this one runs on the host before MUC processing.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Hoist the MUC-prefix check and the component-host set read into one prefix-trie lookup at startup | Removes two string scans per message | low | Checklist (docs/10-performance-playbook.md#5) item 1: the check runs per outbound message on the join and chat path. At the 10k-client replay gate (docs/10 gate M5) the prefix slice plus host-table probe per message is the only work; keep it allocation-free by returning a borrowed verdict |

## Tests and fixtures

Port `tests/prosody/mod_filter_direct_messages_spec.js`. Fixtures under `muc/filters/`: an allowed room message, an allowed component message, a blocked account-JID message with the `not-allowed` reply, and the visitor-node prefix case.

## Open questions

none.
