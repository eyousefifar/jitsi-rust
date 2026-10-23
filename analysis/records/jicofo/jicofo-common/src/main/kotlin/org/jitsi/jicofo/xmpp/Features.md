---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt
lang: kt
loc: 94
kind: source
priority: 1
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: low
requirements: [R-fc-002, R-fc-004]
touchpoints: ["query@http://jabber.org/protocol/disco#info", "caps@http://jabber.org/protocol/caps"]
rust_crates: []
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/FeaturesTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ClientRequirementsConfig.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt]]"
---
## Purpose

The closed enum of disco feature strings the focus understands for endpoints (docs/04-protocol-reference.md#5, XEP-0115 caps). It also defines `FeatureDiscoveryResult`, which separates "the set of features" from "we actually discovered them" (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt:20-94).

## In the system

`XmppProvider.discoverFeatures` produces a `FeatureDiscoveryResult` by mapping disco#info strings through `Features.parseString` (XmppProvider.kt:278-307). `ChatRoomMemberImpl` lazily discovers each occupant once and feeds the caps statistics (jicofo-common/.../muc/ChatRoomMemberImpl.kt:287-296). `Participant` exposes capability checks on top of the set (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:182-224), which gate Jingle offer building and source encoding.

## Behavior notes

1. Each enum constant is one feature string: audio, video, SCTP, RTX, REMB, TCC, source-name, ssrc-rewriting-1, rtp-mid-demux, receive-multiple-video-streams, json-encoded-sources, opus-red, audio-mute, audio-translation, and other items this file lists (jicofo:.../Features.kt:20-71).
2. Entries after `AUDIO_TRANSLATION` exist only to make the xmpp-caps statistics complete and to avoid unknown-feature logs; jicofo itself does not use them (jicofo:.../Features.kt:50-51).
3. `defaultFeatures` is exactly {AUDIO, VIDEO, SCTP} (jicofo:.../Features.kt:74).
4. `parseString` linearly scans the values and silently returns null for unknown strings (jicofo:.../Features.kt:77).
5. `FeatureDiscoveryResult.discovered == false` means the features are an assumed default; absence from that set does not mean the endpoint lacks the feature (jicofo:.../Features.kt:84-91).
6. `featuresNotDiscovered` is the default set with `discovered=false`; it is the value used whenever discovery fails or the connection is down (jicofo:.../Features.kt:94; XmppProvider.kt:281, 286, 294, 297).
7. Consumers: `START_MUTED_RMD` gates the room-metadata start-muted path (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:959); `CLIENT_REQUIREMENTS_1` gates the client-requirements IQ (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt:142).

## Rust design

`enum Feature { Audio, Video, Sctp, Rtx, Remb, Tcc, SourceNames, SsrcRewritingV1, RtpMidDemux, ReceiveMultipleVideoStreams, JsonSources, OpusRed, AudioMute, AudioTranslation, Jibri, Jigasi, Lipsync, E2ee, XmppCaps, Jingle, JingleRtp, JingleIce, Dtls, RtcpMux, Bundle, Rayo, RemoteControl, StartMutedRmd, VisitorsV1, ClientRequirements1 }` in the `focus` crate with `FromStr`/`Display` over the exact strings. Keep fact 4's "return None" parse rule and fact 5's `discovered` flag as a struct `{ features: HashSet<Feature>, discovered: bool }`. Parse cost is negligible, but the port uses a `phf`-style static map anyway; behavior stays identical.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. One linear scan per discovered occupant, cached by `ChatRoomMemberImpl`'s lazy property (ChatRoomMemberImpl.kt:287). No data path.

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/FeaturesTest.kt` (parse round-trip and the unknown-string rule, FeaturesTest.kt:26-27). No fixtures; the strings are in this file.

## Open questions

none
