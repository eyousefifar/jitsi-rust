---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CandidateType.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/CandidateType.java
lang: java
loc: 71
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["candidate@urn:xmpp:jingle:transports:ice-udp:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CandidatePacketExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
---

## Purpose

Enum of the allowed `type` attribute values for `candidate` elements (XEP-0176, RFC 5245), including two legacy Google Talk aliases.

## In the system

`CandidatePacketExtension.getType` decodes the attribute through `CandidateType.valueOf` (jitsi-xmpp-extensions:.../CandidatePacketExtension.java:377-380). The bridge maps ice4j's candidate type string to this enum when advertising (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt:1192). The preference order in `compareTo` enumerates all six values (CandidatePacketExtension.java:395-402).

## Behavior notes

1. Six values, in declaration order: `host`, `prflx`, `relay`, `srflx`, `stun`, `local` (CandidateType.java:33-70).
2. `stun` and `local` are old Google Talk names for `srflx` and `host`; they are distinct enum values, not aliases that normalize (CandidateType.java:62-70).
3. `valueOf` on an unknown or absent string throws `IllegalArgumentException` (CandidatePacketExtension.java:377-380). Callers read the attribute only after a candidate exists, but a malformed wire `type` fails late, at decode time.
4. The comparison order is `host < local < prflx < srflx < stun < relay` (CandidatePacketExtension.java:395-402). Note `local` (host alias) ranks below `prflx`, unlike real `host`.
5. The bridge sorts parsed remote candidates with this order before feeding connectivity checks (jitsi-videobridge:.../IceTransport.kt:863-873).

## Rust design

Plain six-variant enum in `crates/protocol` with exact-match `FromStr` and passthrough `Display`. No alias folding: `stun` and `local` round-trip verbatim because the wire value must be preserved (R-pr-002). Add `PartialOrd` in exactly the fact-4 order for the port of `compareTo`; `Host` and `Local` must not share an ordering slot.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Pure enum; zero allocation, no locks, no syscalls. |

## Tests and fixtures

No upstream test. Cover all six values plus one unknown value in the candidate round-trip fixture; the unknown case pins the strict-decode decision (R-pr-002).

## Open questions

- none.
