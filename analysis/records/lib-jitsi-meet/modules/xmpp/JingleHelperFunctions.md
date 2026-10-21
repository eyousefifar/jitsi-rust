---
id: lib-jitsi-meet:modules/xmpp/JingleHelperFunctions.ts
repo: lib-jitsi-meet
path: modules/xmpp/JingleHelperFunctions.ts
lang: ts
loc: 208
kind: source
priority: 0
target: client
subsystem: client.xmpp.jingle
status: done
decision: adapt
risk: medium
requirements: [R-pr-001, R-fc-003, R-cl-001]
touchpoints: ["json-message (http://jitsi.org/jitmeet) compact sources", "source/ssrc-group (urn:xmpp:jingle:apps:rtp:ssma:0)", "ssrc-info (http://jitsi.org/jitmeet)", "jingle session-initiate"]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/json-sources/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java]]"
---

## Purpose

Decodes the compact JSON source-signaling format that jicofo embeds in `json-message` elements inside Jingle IQs, and expands it in place into standard Jingle `source`/`ssrc-group` elements (modules/xmpp/JingleHelperFunctions.ts:134-208). The compact format exists to cut the size of source signaling to the client and the load on the XMPP server (comment at JingleHelperFunctions.ts:138-139). This is the client half of the `http://jitsi.org/json-encoded-sources` capability (lib-jitsi-meet:modules/xmpp/xmpp.ts:471); the server half is the jicofo offer encoder, so the two must stay byte-compatible.

## In the system

The only production caller is the strophe jingle plugin: on an inbound Jingle IQ it finds `jingle>json-message` children and calls `expandSourcesFromJson(iq, ...)` before the session state machine sees the IQ (lib-jitsi-meet:modules/xmpp/strophe.jingle.js:201-223). `SDP.spec.ts` exercises it against real offers (lib-jitsi-meet:modules/sdp/SDP.spec.ts:1352). The producing side is jicofo's offer/answer builder (jicofo JingleOfferFactory / `Coin` JSON encoder, unverified exact class — see Open questions).

## Behavior notes

1. Compact JSON shape: `{"sources": {owner: [videoSources, videoSsrcGroups, audioSources, audioSsrcGroups]}}`; each source is `{n: name, s: ssrc, m?: msid, v?: truthy means desktop}`, each group is `["f"|"s", ssrc, ssrc, ...]` (JingleHelperFunctions.ts:13-26, 170-177). Fixed element order: video sources, video groups, audio sources, audio groups.
2. Expansion output per source: `<source name ssrc videoType xmlns="urn:xmpp:jingle:apps:rtp:ssma:0">` with an optional `<parameter name="msid" value="..."/>` child and a mandatory `<ssrc-info owner="{endpointId}" xmlns="http://jitsi.org/jitmeet"/>` child (JingleHelperFunctions.ts:44-62).
3. `videoType` is `desktop` when `v` is truthy, else `camera` for any video source; audio sources get none. The comment states jicofo adds the attribute only for desktop (JingleHelperFunctions.ts:36-42).
4. Group semantics expand `f` to `FID` and `s` to `SIM`; anything else yields `semantics=null` (a wire-invalid group) (JingleHelperFunctions.ts:124-132). Children repeat the `<source ssrc>` form, skipping index 0 which holds the semantics letter (JingleHelperFunctions.ts:71-81).
5. Missing `<content>` or `<description>` parents are created on demand, keyed by media type `audio`/`video`; note the created `content` carries no `creator` or `senders` attributes (JingleHelperFunctions.ts:93-116, comment at 98).
6. `expandSourcesFromJson` returns `null` on invalid JSON (logged) and on any payload without a `sources` key (silent — other message types share the element) (JingleHelperFunctions.ts:146-160).
7. The return value maps owner endpoint id to the list of SSRCs in expansion order (video first, then audio); callers use it for logging only in the current tree (JingleHelperFunctions.ts:165-207; lib-jitsi-meet:modules/xmpp/strophe.jingle.js:212-219).
8. The function mutates the IQ DOM in place and leaves the `json-message` elements in place; upstream even notes removal does not work (lib-jitsi-meet:modules/xmpp/strophe.jingle.js:221-222).
9. Clients advertise support with the disco feature `http://jitsi.org/json-encoded-sources` (lib-jitsi-meet:modules/xmpp/xmpp.ts:471); jicofo chooses the encoding per client (unverified, focus side).

## Rust design

No port. Two server-side consequences:

1. `crates/focus` must encode the compact format exactly: field names `n`,`s`,`m`,`v`, the four-slot array order of fact 1, and `videoType` written only for desktop (fact 3). `crates/protocol` should own the types (`JsonEncodedSources`, `CompactSource`, `CompactGroup`) so focus encoding and any test-client decoding share one schema (R-pr-001).
2. For stock-client compatibility tests, `crates/protocol` also needs the expansion direction as a pure function `expand(iq, json) -> Vec<Source>` producing the ssma:0 elements of fact 2 — the golden test compares expansion output against a standard Jingle offer captured from a stock client.

## Performance opportunities

none applies. Runs once per Jingle IQ carrying sources, not per packet or per presence. Checklist (docs/10-performance-playbook.md#5): one DOM build per source (hundreds of elements at 100 endpoints, once per renegotiation), no locks or syscalls. The real win — sending compact JSON instead of expanded XML — is already the design, and it is a focus-side concern: it is why `crates/focus` must keep this encoding (docs/04-protocol-reference.md, source signaling section).

## Tests and fixtures

Behavior reference, nothing ported. Fixture set `jingle/json-sources/`: one `session-initiate` IQ containing both a `json-message` compact payload and the equivalent expanded `source`/`ssrc-group` elements captured from a stock client, so the Rust expander has a golden pair. Upstream coverage: `SDP.spec.ts` uses real jicofo offers (lib-jitsi-meet:modules/sdp/SDP.spec.ts:1340-1360, unverified detail).

## Open questions

1. Which jicofo class writes the compact JSON (offer/answer encoder), and does it match this reader for the `m` (msid) and `v` fields on all paths? Resolve with the jicofo JingleOfferFactory record (exists) and a grep for the JSON keys in `reference/jicofo`.
2. Whether jicofo ever sends a `session-accept`-adjacent IQ with compact sources (the reader handles any action, strophe.jingle.js:203 runs for all inbound Jingle IQs). Same resolution path.
