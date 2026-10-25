---
id: lib-jitsi-meet:JitsiConnectionErrors.ts
repo: lib-jitsi-meet
path: JitsiConnectionErrors.ts
lang: ts
loc: 68
kind: source
priority: 2
target: client
subsystem: client.connection
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["conference@jitsi.org/protocol/focus", "BOSH"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiConnectionEvents.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiConnectionErrors` is the string enum the client reports on `CONNECTION_FAILED`. The values carry the `connection.` prefix and name the failure causes the XMPP layer can produce (lib-jitsi-meet:JitsiConnectionErrors.ts:1-5).

## In the system

Pure data. `JitsiMeetJS` re-exports the enum under `errors.connection` (lib-jitsi-meet:JitsiMeetJS.ts:340). The XMPP module produces the failures that carry these values; `JitsiConnection` forwards them to the app through `CONNECTION_FAILED` (lib-jitsi-meet:JitsiConnection.ts:77-81).

## Behavior notes

1. Eight stable values, all prefixed `connection.`: `conferenceRequestFailed`, `droppedError`, `notLiveError`, `otherError`, `passwordRequired`, `serverError`, `shardChangedError`, `timeLimitError` (lib-jitsi-meet:JitsiConnectionErrors.ts:10-57).
2. `CONNECTION_DROPPED_ERROR` documents a specific server behavior: Prosody throws `item-not-found` when a BOSH session times out after 60 s of inactivity or when the session-id is unknown (lib-jitsi-meet:JitsiConnectionErrors.ts:13-23). This is a wire-visible server fact, not just a label.
3. `SERVER_ERROR` is caused by too many 5xx HTTP responses on BOSH requests; `SHARD_CHANGED_ERROR` by the conference moving to a new shard (lib-jitsi-meet:JitsiConnectionErrors.ts:40-49).
4. `TIME_LIMIT_ERROR` is produced by the conference-request to jicofo: jicofo creates the room on the client's behalf and relays the refusal (lib-jitsi-meet:JitsiConnectionErrors.ts:51-57). `CONFERENCE_REQUEST_FAILED` covers the other conference-request failures (lib-jitsi-meet:JitsiConnectionErrors.ts:8-10).

## Rust design

No port. Client behavior reference. The `xmpp` and `focus` crates must be able to trigger each of these conditions for conformance: BOSH idle timeout, 5xx flood, shard move, and conference-request refusals. A Rust headless test client mirrors the enum as `&str` constants with identical values so assertions compare bytes.

## Performance opportunities

None applies. The file holds constant strings; there is no data path and no allocation (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

Upstream reference test: `JitsiConnectionErrors.spec.ts` checks the exported constants (lib-jitsi-meet:JitsiConnectionErrors.spec.ts). For the corpus: add a BOSH idle-timeout capture that yields `item-not-found` to the xmpp-crate fixtures, since it exercises rule 2 above.

## Open questions

1. Which component decides `notLiveError` versus `conferenceRequestFailed` for a not-yet-live room. Resolve by reading the conference-request reply handling in the Prosody plugins and jicofo `ConferenceIqHandler`. resolved: see analysis/records/jicofo/jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.md (corpus complete)
