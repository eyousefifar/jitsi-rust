---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt
lang: kt
loc: 376
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["connect@jitsi:colibri2", "conference-modify@jitsi:colibri2"]
rust_crates: [quick-xml, serde, url]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConnectTest.kt"]
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connects.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt]]"
---
## Purpose

The colibri2 `<connect>` element: the wire description of one JSON-speaking WebSocket connection the bridge must open out of the conference (recorder, transcriber, translator, voice agent). It lives inside the `<connects>` child of `conference-modify` (docs/04-protocol-reference.md#4, row `<connect>`/`<connects>` at docs/04-protocol-reference.md:70). One Kotlin file defines the element, its five nested child elements, and the Smack provider.

## In the system

Focus side: `ConnectSpec` is the desired-state counterpart; its `toConnect` stamps the delta markers `create`/`expire` onto this wire type (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt:31-44). `Colibri2Session` puts connects in the create request and signals only deltas afterwards (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:302-344).

Bridge side: `ConnectProvider` is registered for element `connect` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:179). The handler forwards connects to `Conference.applyConnects` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:98; Conference.java:1438-1440), which lands in `ExporterWrapper.applyConnects` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt:92). The JSON mirror of this element is `Colibri2JSONSerializer.serializeConnect` (Colibri2JSONSerializer.kt:216-259).

## Behavior notes

1. Element name `connect`, namespace `jitsi:colibri2` (= `ConferenceModifyIQ.NAMESPACE`) (Connect.kt:214-215).
2. Required attributes: `id`, `url`, `protocol`, `type`. Optional booleans `audio`, `video`, `create`, `expire` are written only when true (Connect.kt:43-60, 213-223). The bridge rejects a `create` for an existing id (class doc, Connect.kt:38).
3. `Protocols` has the single value `mediajson` (Connect.kt:200-202). `Types` is `recorder`, `transcriber`, `translator`, `agent`; `agent` "receives the exported audio and injects the agent's audio back as the requested sources" (Connect.kt:204-211).
4. Children: `http-header` with `name`/`value` (Connect.kt:116-127), `ping` with `interval`/`timeout` (Connect.kt:129-140), container `exports` of `export name='...'` (Connect.kt:142-169), container `requests` of `request name='...'` (Connect.kt:171-198). Exports are source names sent out; requests are source names wanted in (Connect.kt:142, 171).
5. Provider validation (Connect.kt:229-260): `id` and `url` missing throw; the url must parse as a URI; its scheme must be `ws` or `wss`; `protocol`/`type` are required and must match an enum via uppercase `valueOf`.
6. Header hardening: the header name must match `[A-Za-z0-9\-]+` (Connect.kt:285) and the value is stripped of CR and LF before storage (Connect.kt:292). This blocks header injection into the outbound WebSocket request.
7. Ping `interval`/`timeout` must parse as ints or the parse throws (Connect.kt:305-314). Missing export/request `name` throws (Connect.kt:357-360).
8. `parseSourceNames` reads a container of named items and leaves the parser on the container end element (Connect.kt:349-375).
9. Bridge-side semantics: `id` keys the connect; expires are applied before creates so one delta can replace a connect; a create for a live id without an expire in the same request is `bad_request`; an update without `create=true` for an unknown id is `bad_request` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt:92-160). Unknown children in `connect` are ignored by the provider's manual loop (Connect.kt:338).

## Rust design

One owned struct in `crates/protocol`:

```rust
pub struct Connect {
    pub id: String,
    pub url: Url,               // url crate; scheme restricted to ws/wss at parse
    pub protocol: ConnectProtocol, // enum, single variant MediaJson (serde rename "mediajson")
    pub kind: ConnectType,      // Recorder|Transcriber|Translator|Agent (serde lowercase)
    pub audio: bool, pub video: bool, pub create: bool, pub expire: bool,
    pub headers: Vec<(String, String)>, // ordered; XML allows duplicates
    pub ping: Option<Ping { interval: u32, timeout: u32 }>,
    pub exports: Vec<String>, pub requests: Vec<String>,
}
```

Parse with `quick-xml`; reject with a typed error mirroring facts 5-7 (missing attribute, bad URI, bad scheme, bad enum, bad header name, CR/LF in value, non-int ping). Rejection conditions are wire-visible through the IQ error; the message strings are not. Keep `headers` a `Vec` to preserve XML child order; the JSON encoding collapses it to a map (Colibri2JSONSerializer.kt:227-234, last duplicate wins), so the collapse happens only at that boundary. Port the CR/LF strip and the ws/wss check exactly (facts 5-6): they are security behavior. Serde derives give the JSON mirror shared with [[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]; XML serialization stays quick-xml.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this is per-IQ control data, not the packet path. 1. Allocations: one owned model per connect; connects change rarely (jicofo sends only deltas, Colibri2Session.kt:312-344). 2. Copies: parse allocates once from bytes. 3. Locks: none. 4. Syscalls: none. 5. At 10x scale: connects are O(1) per conference; join storms add a handful per create IQ. 6. Technique: none applies (S1-S9 target media and transport paths).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse once into the owned model; no attribute-string round trips (upstream re-reads attributes through `getAttributeAsString` per accessor, Connect.kt:62-73) | Removes repeated string decodes per read | low | Checklist item 1: a parsed connect is immutable in the port, so accessors cannot allocate |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConnectTest.kt` wholesale (562 loc). It covers: minimal parse with all defaults (ConnectTest.kt:33-47), create/expire markers (48-66), the agent type (68-75), audio/video (77-100), every missing/invalid required attribute (102-150), header parsing and CR/LF-safe invalid values (152-232), ping parsing and invalid values (274-376), exports/requests parsing and missing names (421-489), and XML round-trips (521-562). Fixtures (`colibri2/`): one `<connect>` with headers, ping, exports, requests; its JSON form from the serializer test. Fixtures gate risk: medium (docs/11 section 3.1 rule 4).

## Open questions

1. Who drives the exporter WebSocket and speaks `mediajson` after the connect is accepted is jvb-side ([[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt]] record, pending). Resolve when that record exists. resolved: the bridge side is the ExporterWrapper record (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.md): Conference constructs it (Conference.java:242,336), applyConnects is the colibri2 entry (Conference.java:1438-1440), and the exporter WS speaks mediajson via MediaJsonSerializer
2. Whether `video` and per-connect `ping` are consumed anywhere in jvb today: the provider parses them, but the exporter-facing consumption is unverified. Resolve by reading ExporterWrapper and the exporter classes in a second pass. resolved: both are consumed: video is rejected with FeatureNotImplemented('Video') (ExporterWrapper.kt:190) and the ping configuration is extracted (ExporterWrapper.kt:202)
