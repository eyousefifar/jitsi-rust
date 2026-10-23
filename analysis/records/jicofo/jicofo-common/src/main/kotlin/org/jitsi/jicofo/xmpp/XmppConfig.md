---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt
lang: kt
loc: 298
kind: source
priority: 1
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: low
requirements: [R-fc-001]
touchpoints: []
rust_crates: [config]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt]]"
---
## Purpose

Configuration for every focus XMPP connection: the client connection, the optional dedicated service connection, and the map of visitor-node connections, plus trusted domains and JID validation (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt:34-64).

## In the system

`XmppServices` builds one `XmppProvider` per config: always the client config, the service config when enabled (otherwise it reuses the client connection), and one per enabled visitor config (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:42-62). Other readers: `BaseBrewery` uses the service reply timeout (jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java:178, 219), `ConferenceIqHandler` uses the client JID and visitor JIDs (XmppServices.kt:121; ConferenceIqHandler.kt:221), the health checker uses the conference MUC JID (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/JicofoHealthChecker.kt:114).

## Behavior notes

1. The shared interface has enabled, hostname, port, domain, username, resource, password, replyTimeout, disableCertificateVerification, useTls, name, xmppDomain, and a derived `jid = username@domain` (jicofo:.../XmppConfig.kt:67-82).
2. The service connection is enabled when the legacy `org.jitsi.jicofo.BRIDGE_MUC_XMPP_HOST` property is set to anything; its hostname, port, domain, username, password, and trust mode fall back to the legacy property names (jicofo:.../XmppConfig.kt:130-196).
3. The client connection uses legacy `org.jitsi.jicofo.HOSTNAME`, `XMPP_PORT`, `FOCUS_USER_DOMAIN`, `FOCUS_USER_NAME`, `FOCUS_USER_PASSWORD`, `XMPP_DOMAIN` as fallbacks (jicofo:.../XmppConfig.kt:198-297).
4. `conferenceMucJid` defaults to `conference.$xmppDomain`, with the legacy MUC-component-prefix override (jicofo:.../XmppConfig.kt:258-266).
5. `clientProxy` is optional; when set, `Util.parseJidFromClientProxyJid` unwraps proxied IQs (jicofo:.../XmppConfig.kt:281-285).
6. Visitor configs parse from a `jicofo.xmpp.visitors` object map keyed by name; each entry requires `hostname` and `conference-service`, and defaults port 5222, username and resource `focus`, reply-timeout 15 s, useTls true, enabled true (jicofo:.../XmppConfig.kt:100-128).
7. `xmppDomain` is optional for the service and visitor configs but required for the client config; it is the top-level domain, distinct from the login domain (jicofo:.../XmppConfig.kt:214-216, 245-248, 156-158, 106).
8. `XmppConfig` also holds `trustedDomains` and `useJitsiJidValidation` under `jicofo.xmpp.*` (jicofo:.../XmppConfig.kt:35-42).

## Rust design

Three structs (`ClientConnectionConfig`, `ServiceConnectionConfig`, `VisitorConnectionConfig`) behind a `ConnectionConfig` trait or enum, loaded at startup from the `config` crate (docs/07 section 3.2). Keep every legacy fallback (facts 2-3) because provisioning tooling sets those names; the new dotted names win when both are present, matching the metaconfig two-candidate order. Keep the defaults of fact 6 and the derived `jid` (fact 1). Parse into owned values once; no lazy per-field config reads, so a bad config fails at boot with one error instead of per-field at first use.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Config loads once at startup. No data path.

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt` (defaults, legacy fallbacks, visitor parsing). Add a TOML fixture set that exercises facts 2-4 and 6; the legacy fallback order is the compat-critical part.

## Open questions

none
