---
id: docker-jitsi-meet:web/rootfs/defaults/settings-config.js
repo: docker-jitsi-meet
path: web/rootfs/defaults/settings-config.js
lang: js
loc: 706
kind: source
priority: 2
target: shared
subsystem: client.config.defaults
status: done
decision: adapt
risk: low
requirements: [R-cl-001, R-cl-003]
touchpoints: ["source-name signaling", "REMBitrate", "transport-cc", "simulcast", "XEP-0215 external services (TURN via server)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[docker-jitsi-meet:web/rootfs/defaults/system-config.js]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]"
  - "[[docker-jitsi-meet:web/rootfs/defaults/meet.conf]]"
---
## Purpose

The env-to-`config.js` mapping for the stock Docker web frontend: every feature flag, codec order, bitrate ladder, analytics, and service URL the client sees by default. It is the deployment-side statement of client capabilities, which the Rust server stack must assume when talking to stock clients (docker-jitsi-meet:web/rootfs/defaults/settings-config.js:1-706).

## In the system

The web container renders this file with env substitutions and appends it to `config.js`, after `system-config.js` (which sets `config.hosts`, `config.bosh`, `config.websocket`) and before any user `custom-config.js` (docker-jitsi-meet:web/rootfs/etc/s6-overlay/scripts/config:145-148). It mutates the global `config` object from the stock `jitsi-meet` app; lib-jitsi-meet consumes the result. Not executed by any Rust component.

## Behavior notes

1. Video capture defaults: resolution 720p ideal/max with 180 min height, 1280 ideal width (docker-jitsi-meet:web/rootfs/defaults/settings-config.js:45-48, 88-94); simulcast on unless disabled (96-98).
2. Codec policy defaults (76-79, 454-455, 151-152): JVB order `AV1, VP9, VP8, H264`; JVB mobile `VP8, VP9, H264, AV1`; P2P `AV1, VP9, VP8, H264`; P2P mobile `H264, VP8, VP9, AV1`. Per-codec bitrate ladders (`maxBitratesVideo` low/standard/high/fullHd/ultraHd/ssHigh) are env-empty by default for AV1, H264, VP8, VP9 (470-596).
3. Client feature flags always set: `config.flags = { sourceNameSignaling: true, sendMultipleVideoStreams: true, receiveMultipleVideoStreams: true }` (102-106) — the wire-visible source-signaling contract with the bridge.
4. Media pipeline toggles default on: REMB (379-381), transport-cc (382-384), and the testing flag `enableCodecSelectionAPI: true` plus `disableAV1DecodeForFF` default true (61, 703-706).
5. P2P: enabled by default with its own codec order; `stunServers` from `P2P_STUN_SERVERS` (149-158). ICE restart flags default off (10-11, 142-143).
6. Recording stack: `config.hiddenDomain = hidden domain` appears only when recording or transcriptions are on (179-182); `recordingService.enabled` follows `ENABLE_SERVICE_RECORDING`, which defaults to `ENABLE_RECORDING` (17-18, 184-194); live-streaming metadata and Dropbox app key are env-gated (196-218).
7. Transcription defaults: `translationLanguages: []`, head `['en']`, captions off, `audioTranslation` disabled with ducked volume 0.15 (34-40, 388-405).
8. Analytics: `rtcstats*` keys only when `RTCSTATS_ENABLED`, pointing at `wss://$PUBLIC_URL_DOMAIN/rtcstats-ws` with 10 s poll (235-242); Amplitude/Google/Matomo keys env-gated (244-271).
9. Dial-in/out and invite service URLs default to Jitsi's public conference-mapper when JAAS components are on, else env-provided (277-295).
10. JAAS block (only with `JAAS_APP_ID`): rewrites hosts, BOSH/WebSocket endpoints, rtcstats to the 8x8 service, hidden domain `recorder.$jaas_domain`, and about twenty service URLs (653-699). In the default self-hosted case the endpoints come from `system-config.js`, not here.
11. UI/behavior defaults relevant to server behavior: `p2p.enabled`, breakout `hideAddRoomButton` inverse of `ENABLE_BREAKOUT_ROOMS` (163), polls and reactions enabled unless disabled (599-602), `roomPasswordNumberOfDigits` 10 for JAAS else env (366-370), `disableThirdPartyRequests` inverse of third-party flag (373).

## Rust design

`decision: adapt`: the client is not a port target (docs/00, ANCHOR); this file is kept as the capability reference for server tests. The `bridge` and `xmpp` crates should encode these defaults as the assumed client profile: source-name signaling on, multiple streams on, codec orders per direction (docs/02), REMB and transport-cc expected, and no P2P STUN unless configured. The self-hosted deployment contract the Rust stack must satisfy: serve `system-config.js`-style hosts/bosh/websocket config separately from feature defaults, and keep hidden-domain semantics identical to the prosody config's `recorder_prefixes` (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua:81).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Client-side config template; the Rust server never runs it. The bitrate ladders and codec orders it configures are inputs to docs/02 media decisions, not server code paths |

## Tests and fixtures

No upstream tests; nothing to port. Use as a fixture source: an integration test asserting the Rust web-config endpoint (if built) emits values matching the default env mapping for the flags in facts 1-4.

## Open questions

1. Exact `system-config.js` contents (hosts, bosh, websocket defaults) live in the sibling file, not in the worklist; resolve by adding that file to a later batch if the client-config surface matters for the Rust deployment story. resolved: the sibling file exists in the clone: reference/docker-jitsi-meet/web/rootfs/defaults/system-config.js; no worklist record covers it, but the source is available for M1 deployment work
