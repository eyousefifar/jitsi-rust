---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt
lang: kt
loc: 55
kind: source
priority: 1
target: focus
subsystem: focus.muc
status: done
decision: port
risk: low
requirements: [R-fc-002, R-fc-007, R-xs-010]
touchpoints: ["MUC roles/affiliations (XEP-0045)"]
rust_crates: []
perf_items: 0
tests_to_port:
  - "jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRoleTest.kt"
fixtures_needed: ["muc/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRoleTest.kt]]"
---
## Purpose

The focus's four-level role model over XEP-0045 role/affiliation pairs: OWNER, MODERATOR, PARTICIPANT, VISITOR (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt:24-35). `fromSmack` maps the raw pair to this model; two extension functions encode "at least moderator" and "at least owner" (MemberRole.kt:37-55).

## In the system

Used by `ChatRoomMember.role` (set in `ChatRoomMemberImpl` from the Smack occupant, ChatRoomMemberImpl.kt:90-92, 197-207), by owner election and authenticated-owner grants in `ChatRoomRoleManager` (ChatRoomRoleManager.kt:80-87, 95-106, 139-163), and by `JitsiMeetConferenceImpl` for visitor logic and mute-permission checks (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:854-967, 1683, 2605). `Colibri2Session` sends `MUCRole.visitor` for visitor endpoints on the colibri2 side (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:139-158).

## Behavior notes

1. Affiliation dominates: `admin` maps to MODERATOR and `owner` to OWNER regardless of the role (jicofo:.../MemberRole.kt:39-43).
2. All other affiliations (`none`, `member`, `outcast`) fall through to the role: `moderator` -> MODERATOR, `participant` -> PARTICIPANT, everything else (including `visitor` and `none`) -> VISITOR (MemberRole.kt:44-48).
3. `hasModeratorRights()` is `this != null && this <= MODERATOR`; `hasOwnerRights()` is `this != null && this <= OWNER`. The comparison uses enum ordinal order, so OWNER and MODERATOR have moderator rights; only OWNER has owner rights (MemberRole.kt:53-55). The declaration order of the enum is load-bearing.
4. The mapping collapses affiliations: an affiliation `member` with role `participant` is PARTICIPANT; there is no MEMBER role in the focus model.

## Rust design

Port as a `#[repr(u8)] enum MemberRole` with the same discriminant order (OWNER=0 ... VISITOR=3) so `<=` maps to `as u8 <=`, plus `fn from_smack(role: Option<XmppRole>, affiliation: Option<XmppAffiliation>) -> MemberRole` over `crates/protocol` XEP-0045 types. Add the two rights helpers as methods. Fact 3's ordinal dependence is the only subtle bit; a compile-time assert on discriminants prevents reordering.

## Performance opportunities

none applies — a four-value enum with pure functions; no allocation, I/O, or locking exists (docs/10-performance-playbook.md#5 checklist items 1-6 all trivially satisfied).

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRoleTest.kt` (the pure `translationLanguages` helper test in the same package belongs to the ChatRoom record). Fixture: one MUC presence per role/affiliation pair of facts 1-2 in `muc/`.

## Open questions

none
