---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt
lang: kt
loc: 412
kind: source
priority: 1
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: high
requirements: [R-fc-001, R-fc-002]
touchpoints: ["caps@http://jabber.org/protocol/caps", "query@http://jabber.org/protocol/disco#info"]
rust_crates: [tokio, tokio-rustls, rustls, quick-xml, tracing, metrics]
perf_items: 3
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt"]
fixtures_needed: ["xmpp/caps.xml", "xmpp/disco-info.xml"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitor.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt]]"
---
## Purpose

The focus's one Smack connection wrapper per XMPP server role: it owns the TCP/TLS connection, the login and reconnect loop, registration state, component discovery, feature discovery, and the MUC room registry (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt:50-51, 339-374, 376-412). The wave-15 colibri2 wire records consume the connection this file provides.

## In the system

`XmppServices` constructs one provider for the client config, one for the service config when enabled (otherwise it reuses the client provider), and one per enabled visitor config (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:42-62). Handlers register on `provider.xmppConnection` (XmppServices.kt:89-115, 139). `JitsiMeetConferenceImpl` creates rooms through `createRoom` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:611). `ChatRoomMemberImpl` calls `discoverFeatures` per occupant (jicofo-common/.../muc/ChatRoomMemberImpl.kt:288). The health checker pings every provider (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/JicofoHealthChecker.kt:139, 155). `VisitorConnectionMonitor` watches registration state of the visitor providers (XmppServices.kt:64-66).

## Behavior notes

1. Connection setup: TCP to config host/port, TLS `ifpossible` (or disabled when `useTls=false`), SASL anonymous when no password is configured, a trust-all manager plus permissive hostname verifier when certificate verification is disabled, and the packet debugger factory when XMPP debug logging is on (jicofo:.../XmppProvider.kt:339-366).
2. The connection always advertises the disco feature `https://jitsi.org/meet/jicofo/terminate-restart` and enables entity caps (jicofo:.../XmppProvider.kt:370-372).
3. A fixed 1-second retry task drives the initial connect until success; Smack's `ReconnectionManager` takes over only after a connection has once succeeded (jicofo:.../XmppProvider.kt:56-58, 113-132).
4. `doConnect` returns "retry" on failure; on login failure it disconnects, removes both listeners, and retries, deliberately bypassing Smack's built-in retry (jicofo:.../XmppProvider.kt:206-238).
5. `reconnectionFailed` disconnects and re-schedules the 1-second task, because stream management can make the reconnection manager give up (jicofo:.../XmppProvider.kt:100-110).
6. `registered` flips true on authenticated (logging stream-management state) and false on close or close-on-error; both close paths increment the `xmppDisconnects` metric (jicofo:.../XmppProvider.kt:67-76, 134-166).
7. After authentication, and only when `xmppDomain` is configured, the provider discovers components (disco identities with category `component`) on the IO pool and fires `componentsChanged` when the set changes; `componentsDiscovered` marks the first completed pass (jicofo:.../XmppProvider.kt:78-92, 147-152, 309-328). `ConferenceRoomFilter` uses that flag to hold room filtering until discovery finishes (XmppServices.kt:133-136).
8. Listener callbacks run on the shared IO pool and never block the connection thread; errors in listeners are caught and logged (jicofo:.../XmppProvider.kt:240-259).
9. On registration the provider sets the connection's `replyTimeout` from config; this is the timeout every `sendIqAndGetResponse` caller inherits (jicofo:.../XmppProvider.kt:261-264; Util.kt:69-76).
10. `discoverFeatures` sends disco#info to one occupant JID; no response or any failure returns `featuresNotDiscovered` (default set, `discovered=false`), and unrecognized feature strings are logged (jicofo:.../XmppProvider.kt:278-307; Features.kt:94).
11. The inner `Muc` registry enforces one active `ChatRoomImpl` per room JID and makes a new join for a just-left room wait on the old room's `leftFuture` (jicofo:.../XmppProvider.kt:267-276, 376-412).
12. `start`/`shutdown` are idempotent through an `AtomicBoolean`; shutdown disconnects and removes the connection listener (jicofo:.../XmppProvider.kt:170-189).

## Rust design

`struct XmppProvider` owning a connection task. The task owns the TLS stream (tokio-rustls) and the XML framing loop (quick-xml streaming over the Stanza reader); it exposes:
- `watch::channel<bool>` for `registered`, `watch::channel<HashSet<Component>>` for components, and a `AtomicBool`-like `components_discovered` flag (facts 6-7).
- A command channel to the task: `Connect`, `Disconnect`, `SendStanza`, `SendIq { iq, reply: oneshot::Sender<Iq> }`, `DiscoverInfo { jid, reply }`, `CreateRoom`.
- IQ response correlation by id in a `HashMap<String, oneshot::Sender>` inside the task; the config `reply_timeout` drives each wait (fact 9).
- Reconnect state machine `Connecting -> Connected -> Authenticated` with the fixed 1-second retry (facts 3-5); keep the metric increments (fact 6) through the `metrics` crate.
- MUC registry: `HashMap<EntityBareJid, RoomHandle>` plus a leaving set; a new join for a leaving room awaits the old room's close future to preserve fact 11's ordering.

`createXmppConnection` becomes the config-to-TLS-connector mapping; TLS policy, anonymous SASL when passwordless, and the trust-all escape hatch port as-is (fact 1), with `rustls` `dangerous` verifier behind the `disable-certificate-verification` flag. Entity caps advertisement (fact 2) belongs to the presence layer.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One connection task with oneshot IQ replies instead of a collector thread per IQ (Util.kt:69-76 blocks a pooled thread until the reply) | Bounded task count under join storms; 15 s timeouts no longer pin threads | low | Checklist item 3: every IQ send in the focus funnels through this connection; docs/10 gate M5 (500 joins/s) multiplies concurrent IQs |
| Stream-parse stanzas with quick-xml event iteration into `crates/protocol` types, no intermediate string per stanza | One parse per stanza; no Smack-style double representation | medium | Checklist item 1: control-plane messages, but join storms and MUC presences at 100+ occupants multiply this |
| Batch presence handling per read batch (process the whole XML chunk before yielding) | Fewer task wakeups per stanza burst | low | Checklist item 6: async technique; keep per-stanza ordering exact |

What breaks first at 10x scale: a single TCP connection serializes all focus traffic; head-of-line blocking on one slow stanza parse delays MUC presences and IQ replies alike. The port must keep parse cost off the socket read loop. None of S1-S8 (media packet path) applies; S9 permessage-deflate does not apply because this is raw XMPP over TCP, and upstream enables no XMPP compression (unverified for all deployments, true for this file). — blocker: needs live observation or the referenced external source

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt` (room registry rules, fact 11). Fixtures gate the wire side: `xmpp/caps.xml` (caps extension with node/ver) and `xmpp/disco-info.xml` (component discovery reply and an occupant feature list, facts 7 and 10). Risk: high because reconnect and registration semantics gate every other focus record; the fixture set plus a scripted reconnect integration test (drop the TCP stream, assert re-login and re-join) is the review gate.

## Open questions

1. Whether Smack's reconnect (after a first success) uses a different backoff than the 1-second task, and whether any client-visible behavior depends on it. Resolve by reading Smack's `ReconnectionManager` constants; the port must then pick one policy. blocked: Smack ReconnectionManager internals (jar not cloned); the port must pick an explicit backoff and document any deviation
2. Which SASL mechanisms anonymous mode negotiates on a stock Prosody. Resolve by capturing a login against the test oracle (docs/08 section 8). blocked: needs a login capture against the test oracle (docs/08 section 8)
