---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt
lang: kt
loc: 187
kind: test
priority: 2
target: focus
subsystem: focus.muc
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"

---
## Purpose

Spec for per-member state derived from MUC presence: mute, region, stats ID, codecs, jigasi/jibri flags, role.

## In the system

Tests [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]] presence processing; the flags it computes drive jigasi/jibri discovery and codec selection.

## Behavior notes

1. Presence from a different occupant JID is rejected (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt:68-73).
2. Defaults before any extension: audio and video muted, no region/statsId/sourceInfos (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt:75-84).
3. SourceInfo JSON sets per-stream mute; a missing stream mutes it, and invalid JSON leaves defaults (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt:86-113).
4. Region and statsId come from their extensions (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt:115-123).
5. The codec list is used as signaled except that vp8 is always appended when missing; legacy `jitsi_participant_codecType` also works (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt:125-144).
6. Jigasi/jibri flags require the feature var and the sender's domain in `jicofo.xmpp.trusted-domains`; a presence without the feature resets the flag (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt:146-166).
7. Role follows the Smack occupant role/affiliation; a null occupant keeps the previous non-visitor role (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt:168-186).

## Rust design

Port as a plain struct updated by presence events in `crates/focus`; trusted-domain check against config. Codec fallback (`vp8` always included) is wire behavior stock clients depend on.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: SourceInfo JSON, FeatureExtension var `http://jitsi.org/protocol/jigasi`, codec lists av1/vp9/vp8 and h264 (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImplTest.kt:87-144).

## Open questions

none.
