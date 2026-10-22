---
id: jitsi-meet:resources/prosody-plugins/mod_features_identity.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_features_identity.lua
lang: lua
loc: 8
kind: source
priority: 1
target: xmpp
subsystem: xmpp.disco
status: done
decision: port
risk: low
requirements: [R-xs-004, R-xs-007]
touchpoints: ["jitsi-add-identity event", "disco#info identity"]
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["disco/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_speakerstats_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_end_conference.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---

## Purpose

Shared event handler that turns the `jitsi-add-identity` event into a disco identity on the main virtual host. Components fire the event; this module registers the identity so clients discover component addresses (jitsi-meet:resources/prosody-plugins/mod_features_identity.lua:1-8).

## In the system

Producer modules call `process_host_module(main_virtual_host, ...)` and fire `jitsi-add-identity` with `{ name, host }`. Known producers: `mod_end_conference.lua` (name `end_conference`, mod_end_conference.lua:98-102) and `mod_av_moderation_component.lua` (name `av_moderation`, mod_av_moderation_component.lua:433-437). The client reads the disco identities of the main host and maps identity type to component address (lib-jitsi-meet:modules/xmpp/xmpp.ts:640-660).

## Behavior notes

1. The module hooks `jitsi-add-identity` on its own host and calls `module:add_identity('component', event.name, event.host)` (jitsi-meet:resources/prosody-plugins/mod_features_identity.lua:5-8). The identity category is always `component`; `name` is the identity type and `host` the advertised name (the component JID).
2. The module itself does no config and holds no state. It must be loaded on the main virtual host for the event to have an effect (jitsi-meet:resources/prosody-plugins/mod_features_identity.lua:1-3).

## Rust design

Port as one line in the `xmpp` crate's disco service: a typed event channel `AddIdentity { category: "component", kind: String, name: String }` consumed by the disco registry (R-xs-004). The registry owns the identity set that `disco#info` replies serve. Components post the event at startup; ordering does not matter because the registry upserts.

## Performance opportunities

none applies. The handler runs once per component at startup. The disco reply path serves cached identities.

## Tests and fixtures

No upstream spec exists for this module. `tests_to_port` is empty. Port the behavior inside the disco conformance fixtures: a `disco#info` against the main host must list the `component` identities registered by the end-conference and av-moderation components. Fixture under `disco/`.

## Open questions

none.
