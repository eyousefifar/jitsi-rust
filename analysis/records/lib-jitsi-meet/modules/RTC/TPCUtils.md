---
id: lib-jitsi-meet:modules/RTC/TPCUtils.ts
repo: lib-jitsi-meet
path: modules/RTC/TPCUtils.ts
lang: ts
loc: 995
kind: source
priority: 0
target: client
subsystem: client.rtc
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["jingle session-accept", "jingle source-add", "colibri2 media payloads", "simulcast rid/simulcast_03 SDP", "SSRC groups FID/SIM"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPUtil.ts]]"
  - "[[lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts]]"
---
## Purpose

`TPCUtils` holds every SDP munging and encoding-parameter calculation for one `TraceablePeerConnection` (lib-jitsi-meet:modules/RTC/TPCUtils.ts:47-51). It computes the sender encodings for simulcast and SVC, munges codec order, Opus fmtp, and bandwidth lines into local and remote SDP, and repairs the SDP shapes that browsers get wrong (`SIM` group injection, `rid` receive lines, SSRC order). The result defines the client answer SDP that jicofo parses and the bridge must accept (docs/03-control-plane.md#3 steps 11 and 12).

This is a behavior reference, not a port target (analysis/ANCHOR.md). The SDP shapes it produces are the contract our focus and bridge must parse.

## In the system

`TraceablePeerConnection` constructs one instance per peerconnection (TraceablePeerConnection.ts:457) and calls it from three places. Local description path: `getLocalDescription` applies `injectSsrcGroupForSimulcast` when not P2P (TraceablePeerConnection.ts:2054). Description munging: `_mungeDescription` runs `mungeOpus`, `mungeCodecOrder`, `setMaxBitrates`, and, for remote descriptions, `_stripSdesMid` (TraceablePeerConnection.ts:1011-1016). Remote description path: `setRemoteDescription` applies `insertUnifiedPlanSimulcastReceive` and `ensureCorrectOrderOfSsrcs` (TraceablePeerConnection.ts:2739-2744). Sender configuration: `getStreamEncodings`, `calculateEncodingsActiveState`, `calculateEncodingsBitrates`, `calculateEncodingsScalabilityMode`, and `calculateEncodingsScaleFactor` feed `_configureSenderEncodings` (TraceablePeerConnection.ts:766, 1081-1097). Constants come from `StandardVideoQualitySettings`: `SIM_LAYERS` rids `1`,`2`,`3` with 4:2:1 scale factors (StandardVideoQualitySettings.ts:22-37) and per-codec bitrate tables (StandardVideoQualitySettings.ts:44-102).

## Behavior notes

1. The constructor deep-clones `STANDARD_CODEC_SETTINGS` and overrides `maxBitratesVideo` entries and, only when the scalability-mode API is enabled, `useSimulcast`/`useKSVC` from `config.js videoQuality` (TPCUtils.ts:67-105). VP8 never has a scalability mode; AV1 and VP9 default to K-SVC (`useKSVC: browser.supportsSVC()`) with simulcast as fallback (StandardVideoQualitySettings.ts:75-102).
2. Codec modes: VP8 always runs simulcast; VP9 without the scalability-mode API runs simulcast; AV1 without that API runs simulcast only when `useSimulcast` is set; with the API, H264 always simulcasts and VP9/AV1 default to full SVC unless `useSimulcast` is configured (TPCUtils.ts:783-805). Full SVC means VP9 or AV1 with the scalability API and no simulcast: one stream with spatial plus temporal scalability (TPCUtils.ts:308-312).
3. Standard simulcast encodings are three rids (`1`,`2`,`3`) at scale factors 4, 2, 1, bitrates `low`, `standard`, `high` (TPCUtils.ts:244-263). Ultra-high capture (2160) uses scale factors 12 and 6 for the lower layers; full HD (1080) uses 6 and 3, so the lower layers stay near 180p and 360p (TPCUtils.ts:220-226).
4. Firefox compatibility: before Firefox 117, and for desktop streams still today, the SDP SSRC order is reversed (4:2:1); the code reverses bitrates and scale factors for those cases (TPCUtils.ts:237-242).
5. SVC-mode encodings are one active encoding with `L3T3` (or `L3T3_KEY` for K-SVC) and two inactive entries; when `useSimulcast` is configured, or the codec is H264 with the DD header extension, all three encodings get `L1T3` instead (TPCUtils.ts:265-295).
6. The active-encoding calculation caps the requested height at the capture height, applies `videoQuality.desktopbitrate` for desktop tracks, and picks spatial layer count by quality level: 2160/1080/720 get three spatial layers, `standard` gets two, lower gets one (TPCUtils.ts:117-173).
7. Screenshare bitrate capping: when `_capScreenshareBitrate` is on and the browser is not WebKit, the lower spatial layers of a desktop track are disabled and the cap bitrate applies; Safari is exempt because it stops sending the desktop stream when only the high layer is enabled (TPCUtils.ts:326-330, comment 314-321).
8. `calculateEncodingsActiveState` computes per-encoding on/off from the requested height: suspended video turns all encodings off (`videoTransferActive`, TPCUtils.ts:376-378); single-stream and full-SVC modes activate only the first encoding; camera keeps a layer on when its height fits the request and always keeps the lowest layer; screenshare keeps the HD layer always and the lower layers only when uncapped (TPCUtils.ts:367-409).
9. `getDesiredMediaDirection` yields `sendrecv` with a local source and `sendonly` without, for source-add operations; otherwise `recvonly` with a local source and `inactive` without (TPCUtils.ts:617-625). `getStreamEncodings` yields one encoding for audio keyed on `audioTransferActive`, and one encoding with `maxBitratesVideo.high` for video without spatial scalability (TPCUtils.ts:633-647).
10. `injectSsrcGroupForSimulcast` adds a `SIM` ssrc-group per three primary FID SSRCs when a simulcast line exists; the comment names Jicofo as the consumer, and Firefox as the browser that never generates the group (TPCUtils.ts:658-706). Applied on every non-P2P local description (TraceablePeerConnection.ts:2054-2056).
11. `insertUnifiedPlanSimulcastReceive` adds three `recv` rids plus a `simulcast_03` line to video m-lines of the remote offer so the client can receive simulcast; m-lines without a local sender, except the first and Firefox 110+ reserved recvonly slots, get their simulcast fields cleared (TPCUtils.ts:717-773). Skipped entirely on browsers that munge simulcast into the local SDP (TPCUtils.ts:720-722).
12. `ensureCorrectOrderOfSsrcs` rewrites each video m-line so the primary SSRC of every FID group precedes its RTX SSRC; unified plan allows only one FID group per m-line (TPCUtils.ts:518-551). Applied to every remote description (TraceablePeerConnection.ts:2744).
13. `mungeCodecOrder` strips high-profile H264 and VP9 variants plus ULPFEC and RED on P2P, then reorders payloads by the preferred codec list when the codec-selection API is unused (TPCUtils.ts:814-856). The P2P comment cites a macOS H264 encoder/decoder level mismatch (TPCUtils.ts:830-833).
14. `mungeOpus` writes `stereo` and `sprop-stereo` 1/0, `maxaveragebitrate`, and `usedtx=1` (not on Firefox) into the Opus fmtp line from the applied audio quality settings (TPCUtils.ts:867-930).
15. `setMaxBitrates` writes a `b=AS` bandwidth line in kbps on video m-lines for VP9 K-SVC and for full SVC without the codec-selection API: `ssHigh` for desktop, otherwise the bitrate for the capture height; all other m-lines get the line cleared, which react-native-webrtc needs because it returns the SDP the app passed (TPCUtils.ts:940-994).
16. `_stripSdesMid` removes the `sdes:mid` header extension from remote SDP on Firefox only; Chrome negotiates it to fix SSRC demuxing, but Firefox demuxes wrong with it (TPCUtils.ts:341-355).
17. `getConfiguredVideoCodec` reads the codec from the sender encodings when the codec-selection API is active, else from the first payload of the remote SDP m-line; it falls back to VP8 (TPCUtils.ts:560-589).

## Rust design

No port. SDP munging is protocol logic; R-cl-003 (docs/05-client-integration-rn.md#5.4) keeps it in TypeScript under the stock client stack.

What our stack must honor from this file:

1. Answer SDP shape. The focus receives the client answer with three `recv` rids plus `simulcast_03`, `SIM` and `FID` groups in primary-first order, reordered codec payloads, and possible Opus fmtp flags. `crates/focus` must parse all of it (R-fc-004, R-fc-005; docs/03-control-plane.md#3 step 11) and must forward the source map to the bridge (`colibri2 media payloads`).
2. Sender constraints. The bridge's `SenderSourceConstraintsMessage` targets must land within the bitrate tables of fact 1 and the capping rules of fact 7, or stock clients will not converge (docs/02-media-plane.md#4.3).
3. Rust mirror for tooling. If we build a headless client, factor this file as a pure `SdpMunger` struct over a parsed SDP with the functions of facts 10 to 17; it is deterministic and unit-testable with SDP goldens. Do not reimplement it as string surgery; use an `sdp` crate parse model equivalent to `sdp-transform`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Memoize `getConfiguredVideoCodec` per m-line and remote-description revision, and share one parsed `_getVideoStreamEncodings` result across the four `calculateEncodings*` calls in one sender update (TPCUtils.ts:367-444, 560-589) | Removes repeated full-SDP `transform.parse` and array rebuilds during renegotiation and quality-change bursts | low | Checklist item 1 (docs/10-performance-playbook.md#5): each `getConfiguredVideoCodec` call without the codec-selection API parses the whole remote SDP; sender updates run per quality change. Output is a pure function of inputs, so caching cannot change the wire. |

Other checklist items: no per-packet work, no locks, no syscalls; at 10x participant scale the cost stays in negotiation, which the focus serializes anyway.

## Tests and fixtures

Upstream reference tests (behavior reference, not ported): `modules/RTC/TPCUtils.spec.ts` (lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts, unverified coverage detail). Decision `adapt` carries no port obligation; if we build the Rust tooling client of the Rust design section, port that spec as SDP golden tests.

Fixtures for our side (`colibri2/` set, consumed by `crates/focus` and `crates/bridge`): a unified-plan `session-accept` with three recv rids and a `simulcast_03` line; an answer carrying `SIM` plus three `FID` groups in primary-first order; and an Opus fmtp with `stereo=1; sprop-stereo=1; usedtx=1`. The bridge must forward all three simulcast layers these SDPs declare (docs/02-media-plane.md#6, R-mx-007).

## Open questions

1. `insertUnifiedPlanSimulcastReceive` marks Firefox 110+ reserved recvonly m-lines as simulcast receivers (TPCUtils.ts:745-749). Confirm the focus tolerates receive-simulcast signaling on m-lines with no local source; resolve with the jicofo `JingleOfferFactory` / `XmppConnection` source-handling records. blocked: needs the M2 conformance replay (Firefox recvonly simulcast vs focus tolerance)
2. The H264 DD (dependency descriptor) path of fact 5 says H264 always uses simulcast when the DD extension is negotiated (TPCUtils.ts:266-268). Confirm whether the bridge parses H264 DD frames for projection; docs/02-media-plane.md#3.5 lists no H264 DD parsing, so the client comment may cover a negotiated-but-unused extension. Resolve with a second pass over `jitsi-media-transform` codec records. resolved: see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.md (corpus complete)
