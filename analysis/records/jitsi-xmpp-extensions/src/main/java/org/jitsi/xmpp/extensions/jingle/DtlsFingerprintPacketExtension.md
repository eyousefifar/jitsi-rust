---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/DtlsFingerprintPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/DtlsFingerprintPacketExtension.java
lang: java
loc: 198
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["fingerprint@urn:xmpp:jingle:apps:dtls:0"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ZrtpHashPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The XEP-0320 DTLS-SRTP `fingerprint` element: hash function, DTLS setup role, the fingerprint value as element text, plus the legacy `required` attribute and a non-standard `cryptex` attribute. This is the DTLS half of every transport on the focus-bridge and focus-client paths.

## In the system

The focus writes an empty placeholder fingerprint in the initial offer; the bridge-allocated transport replaces it before `session-initiate` goes out ([jicofo:.../JingleOfferFactory.java] record fact 2; jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java:111-124). The bridge sets `setup` from the DTLS stack role and `cryptex` from its config when advertising to clients (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt:156-180, 201-213). The focus rewrites the bridge's `actpass` to `active`/`passive` for Octo relays (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:574-611). Providers registered in bridge and focus (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:66-71; jitsi-xmpp-extensions:.../JingleIQProvider.java:163-168). The colibri1 JSON channel serializes the cryptex flag too (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java:158-190).

## Behavior notes

1. Element `fingerprint`, namespace `urn:xmpp:jingle:apps:dtls:0` (DtlsFingerprintPacketExtension.java:34-46).
2. Attributes: `hash`, `setup`, `required`, `cryptex` (DtlsFingerprintPacketExtension.java:40, 52, 70, 76). `setup` values: `active`, `passive`, `actpass`, `holdconn` (comment at lines 54-70; docs/04-protocol-reference.md line 112 maps them to the DTLS role).
3. The fingerprint value is the element text, XML-escaped on serialize (DtlsFingerprintPacketExtension.java:89-92, 143-146; AbstractPacketExtension.java:207-210).
4. `required` was removed in XEP-0320 version 0.2 but the class still parses and writes it; absent parses as false (DtlsFingerprintPacketExtension.java:49-52, 110-115, 164-167).
5. `getRequired`/`getCryptex` use `Boolean.parseBoolean`, so any text other than `true` parses as false; absent means false (DtlsFingerprintPacketExtension.java:110-115, 130-135).
6. `setCryptex` takes a nullable Boolean; null removes the attribute (DtlsFingerprintPacketExtension.java:182-185; AbstractPacketExtension.setAttribute removes on null).
7. `copy()` clones all five fields into a fresh instance; `cloneTransportAndCandidates(copyDtls=true)` uses it (DtlsFingerprintPacketExtension.java:187-197; IceUdpTransportPacketExtension.java:358-366).
8. The bridge consumer is lenient about setup values: it lowercases, maps the known roles, and logs an error for unrecognized ones without failing (DtlsTransport.kt:160-180).

## Rust design

```rust
pub struct DtlsFingerprint {
    pub hash: Option<String>,
    pub setup: Option<String>,      // raw; accessor -> enum DtlsSetup
    pub required: bool,             // absent = false
    pub cryptex: Option<bool>,      // tri-state: absent | true | false-ish
    pub fingerprint: Option<String>,
    pub extra: Vec<(String, String)>,
}
```

Keep `setup` as the raw string on the model and expose `DtlsSetup { Active, Passive, Actpass, Holdconn }` through a fallible accessor. This preserves the upstream split: lenient storage, strict consumers (fact 8), and unknown values still round-trip (R-pr-003). The bridge's strictness lives in `crates/bridge` `DtlsTransport` when ported. `cryptex` stays tri-state because absence is meaningful (the peer may not support it) while `false` is explicit.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: five small strings per element, a few elements per session; negligible. The focus clones fingerprints per relay endpoint (fact 7); the clone is small.
2-4. No copies of media data, no locks, no syscalls here.
5. At 10x scale: cost invisible next to DTLS handshakes themselves.
6. Techniques: none of S1-S9 apply; this is signaling data, not the packet path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Represent `setup` as a one-byte enum plus raw fallback, avoiding re-lowercasing per consumer | Negligible CPU; clarity | low | Checklist item 1: repeated per-transport parse of the same attribute across focus/bridge paths; keep the raw string for wire fidelity |

## Tests and fixtures

No dedicated upstream test; this is the written reason for an empty `tests_to_port` (docs/11 section 3.1 rule 2). The behavior is exercised by `ColibriV2SessionManagerTest` (transport rewrite, listed in the Colibri2Session record). Fixtures: `jingle/session-initiate.xml` (offer with placeholder fingerprint, `setup='actpass'`, `hash='sha-256'`) and a `colibri2/` transport with a bridge fingerprint carrying `cryptex` (facts 2, 8; R-pr-002). The cryptex attribute is non-standard, so the fixture is the compat gate.

## Open questions

- Which hash algorithms appear in real offers (`sha-256` only, or `sha-1` from old clients)? A client capture resolves it; unverified.
- The exact wire casing of `cryptex` values (`true` vs `1`): upstream writes Java `Boolean.toString`, so `true`/`false`. Confirm no client sends `1`; fixture material.
