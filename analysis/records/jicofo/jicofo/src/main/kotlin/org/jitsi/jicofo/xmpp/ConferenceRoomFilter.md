---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt
lang: kt
loc: 105
kind: source
priority: 1
target: focus
subsystem: control.iq
status: done
decision: port
risk: medium
requirements: [R-fc-003]
touchpoints: ["`conference`"]
rust_crates: []
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt]]"

---
## Purpose

`ConferenceRoomFilter` decides which rooms may receive a focus. It accepts the conference MUC domain, tenant sub-domains of it, the discovered breakout-rooms domain (plus its tenant sub-domains), and configured extra domains. Reserved rooms (breweries) are always rejected (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt:24-43).

## In the system

`XmppServices` builds it with the conference MUC JID, the set of brewery JIDs, and a `discoveryPending` closure over the client connection's component discovery (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:125-137). The only caller is `ConferenceIqHandler` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:130-140), which maps a rejection to a `bad-request` IQ with the reason text.

## Behavior notes

1. Reserved-room check runs before the enabled check; a brewery room is rejected even when the filter is disabled (jicofo:.../ConferenceRoomFilter.kt:69-71 vs 72-74).
2. When the filter is disabled, every non-reserved room is accepted (jicofo:.../ConferenceRoomFilter.kt:72-74).
3. Exact domain match against the conference MUC JID or `additionalDomains` accepts (jicofo:.../ConferenceRoomFilter.kt:76-79).
4. Tenant sub-domain rule: same first label as the base domain, then at least one extra label, then the remaining base labels; e.g. `conference.<tenant>.example.com` for `conference.example.com` (jicofo:.../ConferenceRoomFilter.kt:80, 97-104). Labels come from splitting the JID string on '.', relying on jxmpp normalization (jicofo:.../ConferenceRoomFilter.kt:59-62, 95).
5. While component discovery is pending and no breakout address is known, all rooms are accepted; otherwise the discovered breakout domain and its tenant sub-domains accept (jicofo:.../ConferenceRoomFilter.kt:83-91).
6. `breakoutAddress` is a `@Volatile` field written externally on discovery completion (jicofo:.../ConferenceRoomFilter.kt:54-56); the doc comment explains the pending-accept rationale (jicofo:.../ConferenceRoomFilter.kt:39-40).
7. Rejection reason strings: "the room is reserved for internal use", "the domain is not a conference MUC domain" (jicofo:.../ConferenceRoomFilter.kt:70, 92).

## Rust design

A plain struct with `breakout_address: RwLock<Option<String>>` (or owned by the discovery task and passed per call). `rejection_reason(room) -> Option<&'static str>` is pure; port facts 1-7 exactly. Label comparison on the normalized lowercase domain string; `crates/protocol` JID type supplies labels. No async. The `discoveryPending` closure becomes a shared `AtomicBool`-style flag from the XMPP discovery task.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Precompute base-domain label vectors once instead of splitting the conference JID on every call (upstream splits per call, jicofo:.../ConferenceRoomFilter.kt:62, 95) | Removes two string splits per conference request | low | Checklist item 1: runs once per `conference` IQ; join storms (docs/10 gate M5) multiply it, so keep it allocation-light |

No other techniques apply.

## Tests and fixtures

Port `ConferenceRoomFilterTest.kt` (reserved rooms, disabled filter, tenant sub-domains, pending discovery, breakout address). No fixtures needed; pure logic over JID strings.

## Open questions

none.
