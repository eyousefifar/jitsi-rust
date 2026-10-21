---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CandidatePacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/CandidatePacketExtension.java
lang: java
loc: 437
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["candidate@urn:xmpp:jingle:transports:ice-udp:1"]
rust_crates: [quick-xml, bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CandidateType.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/UdpCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RemoteCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java]]"
---

## Purpose

Abstract base for every Jingle `candidate` element (XEP-0176). It defines the thirteen ICE attributes, typed accessors, and a candidate-type preference order used for connectivity-check prioritization.

## In the system

Three concrete subclasses pin the namespace: `IceCandidatePacketExtension` (ice-udp), `UdpCandidatePacketExtension` (raw-udp), `RemoteCandidatePacketExtension` (ice-udp `remote-candidate`). `IceUdpTransportPacketExtension` holds candidates in a synchronized list and routes children by type, checking the remote subclass first because it extends the base (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java:75-76, 271-283). The bridge builds each advertised candidate in `toCandidatePacketExtension` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt:1176-1207) and sorts parsed remote candidates with `compareTo` before starting checks (IceTransport.kt:863-873). The colibri1 JSON channel reuses the class generically (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java:118-137). Parsing is generic: all XML attributes are copied into the map, and provider dispatch happens per subclass namespace (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:87-97).

## Behavior notes

1. Attribute names: `component`, `foundation`, `generation`, `id`, `ip`, `network`, `port`, `priority`, `protocol`, `rel-addr`, `rel-port`, `type`, `tcptype` (CandidatePacketExtension.java:34-104). Constants fix component 1 = RTP and component 2 = RTCP (CandidatePacketExtension.java:39-44).
2. Typed accessors: `component`, `generation`, `network`, `port`, `rel-port` are ints; `foundation`, `id`, `ip`, `protocol`, `rel-addr`, `tcp-type` are strings; `type` is the `CandidateType` enum (CandidatePacketExtension.java:123-380).
3. `setPriority` takes a long but `getPriority` returns `getAttributeAsInt` (CandidatePacketExtension.java:277-290). ICE priorities fit 31 bits, so truncation is theoretical; the port should still widen to i64.
4. `getType` calls `CandidateType.valueOf` and throws `IllegalArgumentException` on an unknown or missing value (CandidatePacketExtension.java:377-380). Decode failure is therefore late, not at parse time.
5. `compareTo` orders by type only: `host < local < prflx < srflx < stun < relay`; equal types compare 0 (CandidatePacketExtension.java:390-419). Java's `sorted()` is stable, so the original wire order breaks ties on parse.
6. Attributes live in a `LinkedHashMap`; `toXML` writes them in insertion order and skips nulls (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java:93, 160-168).
7. The generic provider copies every parser attribute, including unknown ones, so forward-compatible attributes survive a parse-serialize cycle (DefaultPacketExtensionProvider.java:87-97, R-pr-003). The element carries no text and no typed children.
8. Bridge writer mapping: `component` from the transport component id, `generation` from the ICE agent, generated `id`, `network` always 0, `protocol` from the transport name, `type` via `CandidateType.valueOf`, and private `rel-addr`/`rel-port` anonymized to `0.0.0.0`/`9` when the config forbids advertising them (IceTransport.kt:1183-1204).
9. JSON serialization for the bridge channel flattens the whole attribute map, so JSON keys equal the XML attribute names (JSONSerializer.java:118-137).

## Rust design

One struct in `crates/protocol`, no subclass hierarchy:

```rust
pub struct Candidate {
    pub component: Option<i64>, pub foundation: Option<String>,
    pub generation: Option<i64>, pub id: Option<String>,
    pub ip: Option<String>, pub network: Option<i64>,
    pub port: Option<i64>, pub priority: Option<i64>,
    pub protocol: Option<String>, pub rel_addr: Option<String>,
    pub rel_port: Option<i64>, pub tcp_type: Option<String>,
    pub kind: Option<CandidateType>,
    pub extra: Vec<(String, String)>,  // unknown attrs, insertion order (R-pr-003)
}
```

Serialize in the upstream attribute order for named fields, then `extra`. `Ord` on `CandidateType` reproduces fact 5; the remote-candidate sort must use a stable sort. Namespace variants (`IceUdp`/`RawUdp`/`Remote`) are a separate discriminator owned by the transport model. Absent-attribute semantics: typed getters in upstream throw parse exceptions from `getAttributeAsInt` on missing values; the port keeps `Option` fields and moves strictness to the consumer (jvb validates when building checks).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per message: one `LinkedHashMap` entry per attribute, boxed values, per candidate; a transport-info carries a handful of candidates. `Vec<(String, String)>` with `Cow<'_, str>` parse into borrowed storage removes most of it.
2. Copies: attribute values are copied string-to-string on parse and again on serialize; one copy is removable with `Cow`.
3. Locks: none here, but the owning transport guards its list with `synchronized` per access (IceUdpTransportPacketExtension.java:185-241); move to the owning task.
4. Syscalls: none.
5. At 10x scale: a 500/s join storm parses ~10 candidates per offer; per-attribute heap churn dominates; nothing breaks structurally.
6. Applied: checklist item 1-2 reductions below. S1-S9 do not apply (no media path, no connection).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse attributes into `Cow<str>`/small-string storage, serialize from borrowed slices | Removes ~13 heap allocations per candidate on the parse path | low | Checklist item 1: join storms multiply candidate counts (docs/10 gate M5) |
| Stable-order `Vec` instead of `LinkedHashMap` for the attribute map | Less boxing; deterministic wire order for free | low | Checklist item 1; insertion order is already the wire contract (fact 6) |

## Tests and fixtures

No dedicated upstream test exists (the jingle test package holds only `PayloadTypePacketExtensionTest`); per docs/11 section 3.1 rule 2 this is the written reason for an empty `tests_to_port`. Required fixtures: a session-initiate candidate list with all attribute types plus a private-rel-addr case (fact 8), a transport-info carrying candidates, and a `conference-modify` transport (`colibri2/`). Round-trip is the acceptance gate (R-pr-002).

## Open questions

- Whether any peer sends `priority` above `i32::MAX` in the field; unverified. A corpus scan resolves it; keep i64 regardless.
- Whether remote-candidate wire order is semantically load-bearing beyond the stable sort; resolve when porting `IceTransport` addRemoteCandidates.
