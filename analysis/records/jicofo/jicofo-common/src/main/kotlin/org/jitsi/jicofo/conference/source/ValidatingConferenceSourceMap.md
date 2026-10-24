---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt
lang: kt
loc: 358
kind: source
priority: 1
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: high
requirements: [R-fc-004]
touchpoints: ["jingle:source-add/source-remove (XEP-0339 ssma)", "source (urn:xmpp:jingle:apps:rtp:ssma:0)"]
rust_crates: [tracing]
perf_items: 1
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt"]
fixtures_needed: ["source-signaling/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcValidationPerfTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt]]"
---
## Purpose

`ValidatingConferenceSourceMap` is the conference's authoritative source state. It extends [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]] with validated add and remove operations (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt:24-39). Validation rejects SSRC and MSID conflicts between endpoints, per-endpoint limits, and structurally invalid sets, and it leaves the map unchanged on any rejection. This is the gate that keeps one client's signaling from corrupting another endpoint's media.

## In the system

`JitsiMeetConferenceImpl` owns the single instance and constructs it with `max-ssrcs-per-user` and `max-ssrc-groups-per-user` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:267; jicofo:jicofo/src/main/resources/reference.conf:30-33, defaults 20 and 20). It calls `tryToAdd` on `source-add` and initial signaling (JitsiMeetConferenceImpl.java:1459, 1539), `tryToRemove` on `source-remove` (JitsiMeetConferenceImpl.java:1497), `remove(owner)` on endpoint leave (JitsiMeetConferenceImpl.java:1579), and `unmodifiable()` for read-only snapshots such as offers and debug state (JitsiMeetConferenceImpl.java:1627). The accepted sets flow to the bridge via `updateParticipant` and to other clients via `propagateNewSources` (JitsiMeetConferenceImpl.java:1468-1476).

## Behavior notes

1. Two reverse indexes detect cross-endpoint conflicts in O(1): `ssrcToOwnerMap` and `msidToOwnerMap` (ValidatingConferenceSourceMap.kt:47-54). The `add`/`remove` overrides keep them in sync with the base map, all under `syncRoot` (ValidatingConferenceSourceMap.kt:182-237).
2. `tryToAdd` (ValidatingConferenceSourceMap.kt:73-120), all under the lock:
   - Rejects `ssrc <= 0 || ssrc >= 2^32` with `InvalidSsrcException` (78-80).
   - Rejects an SSRC already present in `ssrcToOwnerMap`, even for the same owner; re-signaling an identical source is invalid, not idempotent (81-84).
   - Rejects an MSID owned by a different endpoint with `MsidConflictException`; the same owner may reuse its MSID (85-89).
   - Checks the SSRC limit inside the per-source loop using `existing.size + toAdd.size` (90-92).
   - Silently ignores empty groups and duplicate groups already present; rejects a group containing an unsignaled SSRC with `GroupContainsUnknownSourceException` (100-109).
   - Enforces `maxSsrcGroupsPerUser` after group filtering (110-112).
   - Runs `validateEndpointSourceSet` on the resulting per-endpoint set (115), then commits and returns the accepted subset, which may differ from the input because of the ignored groups (117-119).
3. `tryToRemove` (ValidatingConferenceSourceMap.kt:141-179): an empty request returns empty; removal with no existing sources throws `SourceDoesNotExistException`. Sources match by SSRC only, tolerating different MSIDs or media types on removal (150-155). All requested groups must exist exactly (158-160). Any existing group containing a removed SSRC is removed automatically (163-168). The result is validated, then committed; the return value is the actual removal including auto-removed groups (170-178).
4. `sourceSetRemoved` unmaps an MSID only when no remaining source of that owner still uses it (ValidatingConferenceSourceMap.kt:225-237). SSRCs unmap unconditionally.
5. `validateEndpointSourceSet` (ValidatingConferenceSourceMap.kt:248-307) enforces, per endpoint set: every grouped SSRC has a source entry; FID groups have exactly 2 SSRCs; grouped sources have an MSID; all sources in one group share that MSID (250-277). Then, per media type, it groups sources by their extended simulcast group and rejects two groups sharing an MSID (280-306).
6. `groupBySimulcastGroup` (ValidatingConferenceSourceMap.kt:310-335) associates an RTX source with its FID primary's SIM group, so `FID(1,4)` under `SIM(1,2,3)` shares one MSID namespace with the SIM group. A source in no group forms a dummy single-source group. The upstream comment documents the O(s*g^2) cost and bounds s <= 20, g <= 4 (293-294).
7. The error hierarchy is one sealed `ValidationFailedException` with eleven concrete types (ValidatingConferenceSourceMap.kt:339-358). Two `IllegalStateException` throws inside validation mark internal invariants that filtering should have prevented (252-261).
8. Inherited plain `add`/`remove` bypass validation; upstream uses them only internally and for leave-time cleanup (ValidatingConferenceSourceMap.kt:25-27, 182-218).

## Rust design

One struct owned by the conference task, extending the base map from the [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]] record design. Keep the two reverse indexes as `HashMap<u32, String>` and `HashMap<String, String>`. Replace the exception hierarchy with one `enum ValidationError` carrying the same eleven cases plus the two internal invariant cases as unreachable/bug variants; every case maps to a distinct Jingle error reply in the caller, so the enumeration is wire-visible and must not collapse (R-fc-004). Port `try_to_add` and `try_to_remove` as atomic functions: validate a cloned candidate, then commit; or validate against the current state and mutate only after all checks pass. The second form avoids the clone and matches upstream's throw-before-commit contract (facts 2-3). Port `validate_endpoint_source_set` and `group_by_simulcast_group` exactly, including the MSID-per-group rule; screenshare and camera sources of one endpoint keep distinct MSIDs by this rule, and breaking it would merge their layer behavior in clients.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per validation: the candidate sets in `tryToAdd`/`tryToRemove` (97-117, 170-176) plus the group map in validation (295-298). All small and bounded by 20 sources.
2. Copies: validation clones the resulting set before commit. The port validates in place and mutates after success, removing one clone per accepted update.
3. Locks: one monitor per operation (73, 141, 182, 189, 205, 212). Replaced by conference-task ownership, per the base record.
4. Syscalls: none.
5. At 10x scale: linear `sources.find { it.ssrc == ssrc }` inside validation runs per grouped SSRC (258), bounded by the 20-SSRC limit, so nothing breaks first. The reverse indexes already make cross-endpoint checks O(1).
6. Applied techniques: none from sections 2-4; signaling-rate validation logic.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Validate-and-commit without cloning the candidate set | One set clone removed per accepted source update | low | Checklist item 2: upstream's throw-before-commit builds full candidate sets (ValidatingConferenceSourceMap.kt:114-119, 170-174); ordered checks against current state give the same atomicity |

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt`. It covers SSRC range and duplicate rejection, MSID conflicts, both limits, unknown-source groups, duplicate and empty group tolerance, SSRC-only removal matching, automatic group removal, and the group-MSID validation rules. Required because risk: high (docs/11 3.1.4): this is the admission gate for all client source signaling, and each error case maps to a distinct Jingle error on the wire. Fixture: reuse `source-signaling/`, adding one accepted `source-add` and one rejected update per error case with the resulting unchanged map state.

## Open questions

1. How `JitsiMeetConferenceImpl` maps `ValidationFailedException` cases to Jingle error conditions. Resolve when writing the conference record; the port needs the exact error strings. resolved: the JitsiMeetConferenceImpl record documents the source-add failure mapping (corpus complete — see analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.md)
2. Whether the SSRC limit check placement inside the loop (fact 2) can reject a valid two-source update where the first source duplicates an existing SSRC; the duplicate check fires first, so probably not, but confirm with a test during the port. blocked: port-time test: two-source update where the first source duplicates an existing SSRC
