---
id: jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_message_moderation.lua
lang: lua
loc: 522
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.message-moderation
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-011, R-xs-024]
touchpoints: ["urn:xmpp:fasten:0 apply-to", "urn:xmpp:message-moderate:1 moderated", "urn:xmpp:message-retract:1 retract", "urn:xmpp:message-correct:0 replace", "urn:xmpp:hints no-store", "muc#roominfo_messageModerationEnabled disco form field"]
rust_crates: [tokio, quick-xml, tracing]
perf_items: 1
tests_to_port: ["tests/prosody/lua/mod_muc_message_moderation_spec.lua"]
fixtures_needed: ["muc/message-moderation/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Server side of chat message moderation (XEP-0425), correction (XEP-0308), and retraction (XEP-0424) for Jitsi MUC rooms. It applies each operation to the room history itself, so a joining client receives a correct room without any client-to-client replay (jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua:1-7, 59-65). It runs on the conference MUC component and, with `main_domain` set, on the visitor prosody MUC component (71-80).

## In the system

The client half is `lib-jitsi-meet:modules/xmpp/ChatRoom.ts`, which sends all three requests (ChatRoom.ts:1380, 1420-1431, 1477-1483), parses the room's `apply-to` moderation broadcast (1732-1752), `replace` (1761), and top-level `retract` (1779-1792), and gates the actions on the disco field this module advertises (724-731). `mod_visitors.lua:400` hooks `jitsi-message-moderated` to fan the broadcast out to visitor nodes; the room's own `broadcast_message` cannot reach them (273-276). On visitor nodes the hook runs at priority 60, above `mod_fmuc` at 55, and falls through so FMUC routing is unchanged (394-396, 515-517). The room history table `room._history` is Prosody's MUC history, which `find_history_entry` and `remove_corrections` scan in place.

## Behavior notes

1. Request parsing accepts three shapes on groupchat messages. Moderation: `apply-to` (`urn:xmpp:fasten:0`) with `id` wrapping `moderated` (`urn:xmpp:message-moderate:1`) with a nested `retract` (`urn:xmpp:message-retract:1`) and optional `reason` (jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua:103-119). Correction: top-level `replace` (`urn:xmpp:message-correct:0`) with `id` plus a body (123-137). Retraction: top-level `retract` with `id` (142-150). The nested retract inside `apply-to` never matches the retraction parser (139-141).
2. Dispatch order on `muc-occupant-groupchat` (priority 10, main prosody) is moderation, then correction, then retraction; non-groupchat stanzas pass through (jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua:354-377, 519).
3. Moderation requires the sending occupant to hold role `moderator`; otherwise the module replies `auth/forbidden` and stops the stanza (247-253).
4. When the target is in history the entry becomes a tombstone: body and `replace` children removed, any prior `moderated` marker removed, then `<moderated by='sender-nick'><retracted stamp/>[<reason/>]` added (201-222, 260-262). Stored corrections of the target are removed regardless of author (265-266).
5. When the target aged out of the history window the moderation still stands for the room; only the tombstone is absent (256-259).
6. The room broadcasts its own announcement from the room JID: `apply-to` wrapping `moderated by='nick'><retract/>` plus `reason`, with a `no-store` hint; the occupant's request is not relayed (224-242, 268-279).
7. The broadcast fires `jitsi-message-moderated` so `mod_visitors.lua:400` can fan it out (272-276).
8. Correction with no history entry (aged out or retracted) is relayed to the room but forced `no-store` and not archived (282-297).
9. Correction of an existing entry is honoured only for its author (`auth/forbidden` otherwise) and only while unmoderated (`cancel/not-allowed`); an honoured correction is relayed untouched and the room archives it, replaying it after the original (299-318).
10. Retraction is honoured only for the author (`auth/forbidden`); the history entry is removed outright, the author's own corrections for the target are dropped, the stanza is forced `no-store`, and the author's retraction stanza itself reaches the room (321-352).
11. `muc-add-history` at priority 10 refuses to store moderation broadcasts and retractions as their own history entries; corrections are stored (477-504).
12. Visitor-node mode (`main_domain` set) registers `handle_main_groupchat` at priority 60 and never registers the checking handlers; the main prosody already checked them (508-520). Retractions remove the local entry when `may_apply_locally` allows it: stanzas from non-local occupants (relayed by the main prosody) always apply, local occupants must match the author (380-424).
13. Visitor-node moderations arrive only from the main room (no occupant); the `from` host must end with `main_domain`, then the module tombstones locally, removes corrections, rebuilds the broadcast locally, and routes it only to occupants whose bare host equals the local domain (429-473).

## Rust design

Port as a MUC message pipeline stage in the `xmpp` crate (R-xs-010, R-xs-024). Types: `MessageOperation::Moderate { target: MessageId, reason: Option<String> } | Correct { target, body } | Retract { target }`, parsed once from the stanza. Room state gains `history: Vec<HistoryEntry>` plus an id-to-index map kept in step by insert, tombstone, and remove. The tombstone is a cloned entry with a `Moderation { by, reason, stamp }` marker; the no-store hint becomes a `Store::No` flag on the routed stanza instead of a child rewrite.

The three checks map to one `authorize_operation` function returning `Forbidden { who }` or `NotAllowed { why }`, rendered as the exact error conditions of facts 3, 9, and 10. The visitor-node split becomes a flag on the room service (`visitor_main_domain: Option<String>`); the local-only fanout of fact 13 filters occupants by home-server domain before `route_to_occupant`. The `jitsi-message-moderated` event becomes a typed channel event consumed by the visitors port.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep an id-to-index map next to the history vector so `find_history_entry` and `remove_corrections` stop scanning | Small to moderate on edit-heavy rooms; O(history) per operation becomes O(1) | medium | Checklist (docs/10-performance-playbook.md#5) items 1 and 5: every moderation, correction, and retraction scans history newest-first twice (facts 2, 4, 10). At 10x message rate the scans stack behind the message lock. The vector order must stay the replay truth (fact 11) |

## Tests and fixtures

Port `tests/prosody/lua/mod_muc_message_moderation_spec.lua` (jitsi-meet:tests/prosody/lua/mod_muc_message_moderation_spec.lua). It asserts the moderation tombstone, the error conditions, and the history skip behavior; the spec also checks that `jitsi-endpoint-message-received` stays untouched (line 397). Fixtures under `muc/message-moderation/`: a moderator request plus the room broadcast, a non-moderator rejection, a same-author correction relay, a foreign-author rejection, a retraction removal, and the join replay showing tombstone then correction order.

## Open questions

1. The exact Prosody history cap that bounds `room._history` (facts 4-5 depend on "aged out"). Resolve from the Prosody MUC module config when the history port lands. resolved: the history cap is the room history length: Prosody muc/mod_muc.lua:310 (muc_room_default_history_length) via plugins/muc/history.lib.lua get/set_length (clone verified)
2. Whether `broadcast_message` orders the moderation broadcast against in-flight corrections deterministically. Resolve with a fixture capturing edit-then-moderate in the same tick. blocked: moderation-vs-correction ordering — needs a fixture capturing edit-then-moderate in one tick
