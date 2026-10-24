---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt
lang: kt
loc: 226
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: medium
requirements: [R-fc-003]
touchpoints: ["<clientrequirements> + <missing-feature> (clientrequirements)"]
rust_crates: [tokio, quick-xml, metrics, tracing]
perf_items: 1
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt"]
fixtures_needed: ["clientrequirements/", "muc-presence/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ClientRequirementsConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceMetrics.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/ClientRequirementsIq.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/MissingFeatureExtension.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt]]"
---
## Purpose

Per-conference gate for minimum client capabilities (docs/03-control-plane.md#3 step 8). It checks each MUC member's discovered features against `ClientRequirementsConfig`, notifies members that miss a requirement (IQ or chat message), and reports whether the member may be invited. Members missing a `HARD` requirement stay in the MUC but are never invited.

## In the system

`JitsiMeetConferenceImpl` owns one instance and calls it at three points: `checkAndNotify` before inviting a member (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:943-948), `getRejectedCount` inside the min-participants computation (lines 1062-1068), and `memberLeft` on leave (line 1102). Config is the global `ClientRequirementsConfig` singleton (ClientRequirementsHandler.kt:50); the sender closure is injectable for tests (lines 51-54).

## Behavior notes

1. When `config.enabled` is false the check always passes (ClientRequirementsHandler.kt:69-72).
2. One check per occupant JID, ever: `checked` caches the `Verdict`; later calls (re-invites) return the cached result without notifying again (lines 58-59, 74-79, 106-108).
3. Jibri, jigasi, and transcriber members are exempt (lines 81-84). Undiscovered features pass with a metric bump, never fail closed (lines 91-97).
4. Reject rule: any missing `HARD` requirement rejects, and only when `config.enforce` is true; otherwise the run is a dry run (lines 104-105).
5. Notification transport depends on the endpoint: members advertising `CLIENT_REQUIREMENTS_1` get one `ClientRequirementsIq` with action `REJECT`/`WARN`; others get one plain chat message per missing feature (lines 141-152, 154-179).
6. Dry-run honesty: with enforce disabled, the IQ reports every level as `SOFT` so the client never learns it was "rejected" (lines 163-165). Message bodies differ for enforced HARD vs warning cases (lines 181-195).
7. Metrics: per-feature missing counters with `feature`/`level` labels, a rejected counter, a not-discovered counter, and notification counters labeled by transport `iq`/`message` (lines 95, 111-115, 144, 149; names in [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceMetrics.kt]).
8. `memberLeft` removes the cached verdict and returns whether the member had been rejected (lines 133-135); `rejectedCount` counts live rejected members (lines 138-139).

## Rust design

Owned by the conference actor (not shared): `HashMap<OccupantJid, Verdict>` inside the actor state, which deletes both `synchronized` blocks (lines 74, 106, 133, 139, 210). `check_and_notify(member) -> bool` becomes an actor message returning the verdict. The sender closure becomes a `StanzaSink` trait with the XMPP connection as default, keeping tests able to inject a fake. IQ/message building moves to `crates/protocol` `clientrequirements` types with `quick-xml`; preserve the exact action/level logic of facts 5-6 and the message strings verbatim (clients render them).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Check runs at most once per member and the config requirements list is tiny; keep the feature-set lookup a `HashSet` and skip re-serialization of the IQ when cached | No measurable change; guards against accidental O(members x requirements) re-checks on re-invites | low | Checklist item 5: at 10x scale a bridge-failure mass re-invite re-runs `checkAndNotify` for every member (Impl re-invite path); the cache makes that O(1) per member as upstream does |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandlerTest.kt` (covers cache-once, exemption, enforce on/off, IQ vs message transport against an injected sender). Fixtures: `clientrequirements/` (a REJECT and a WARN `ClientRequirementsIq` with `missing-feature` children, and a fallback chat message), `muc-presence/` (member caps showing `CLIENT_REQUIREMENTS_1`).

## Open questions

1. Exact `Features.CLIENT_REQUIREMENTS_1` namespace string lives in the xmpp package, not here; resolve when porting `Features` ([jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt], unverified this pass). resolved: verified: Features.kt:71 pins CLIENT_REQUIREMENTS_1 = 'http://jitsi.org/client-requirements-1' (jicofo-common)
