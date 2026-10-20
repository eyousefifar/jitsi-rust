---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt
lang: kt
loc: 23
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociationStore.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
---

## Purpose

A three-value enum that classifies the relationship between a primary SSRC and a secondary SSRC: retransmission (`RTX`), simulcast (`SIM`), or forward error correction (`FEC`). It keys every secondary-SSRC lookup in the bridge.

## In the system

Signaling populates the associations. `Colibri2ConferenceHandler` maps SDP source-group semantics to this enum: `FID` to `RTX`, `SIMULCAST` to `SIM`, `FEC` to `FEC` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:380-388). `SsrcAssociation` carries the type as a field (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt:21-24). Consumers: `RetransmissionSender` resolves the RTX SSRC before encapsulating a retransmission (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt:71), and `RtpEncodingDesc.getSecondarySsrc` reports `rtx_ssrc`/`fec_ssrc` in stats (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt:172-173). The remote view goes through `StreamInformation.getRemoteSecondarySsrc` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:61).

## Behavior notes

1. Exactly three values: `RTX`, `SIM`, `FEC` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt:19-23).
2. `SIM` associations are signaling-only for this module: `Colibri2ConferenceHandler` refuses to derive a Colibri association for `SIM` groups (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:380). `unverified`: whether any other main-tree code reads `SIM` back out of a store.

## Rust design

`enum SsrcAssociationType { Rtx, Sim, Fec }` in `bridge::pipeline`. No data, no behavior, no change from upstream. It keys a `HashMap<(u32 /*primary ssrc*/, SsrcAssociationType), u32>` in the per-endpoint stream-information store that replaces `SsrcAssociationStore`.

## Performance opportunities

None applies. The enum is only touched at signaling time and on retransmission events, not per forwarded packet (RetransmissionSender.kt:71 runs per NACK-triggered retransmission). Checklist items 1-6 of docs/10-performance-playbook.md#5 concern per-packet cost; this type has none.

## Tests and fixtures

No upstream test targets this enum directly; `tests_to_port` is empty for that reason. Coverage arrives with the consumers: the `RetransmissionSender` tests (RTX lookup) and the `Colibri2ConferenceHandler` tests (semantics mapping) exercise every value. No fixtures needed.

## Open questions

- Confirm every reader of `SIM` (see fact 2) when the `SsrcAssociationStore` and `Colibri2ConferenceHandler` records are written.
