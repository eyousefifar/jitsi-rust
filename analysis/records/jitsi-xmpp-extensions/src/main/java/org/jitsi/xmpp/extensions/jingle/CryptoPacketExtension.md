---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CryptoPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/CryptoPacketExtension.java
lang: java
loc: 316
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["crypto@urn:xmpp:jingle:apps:rtp:1", "encryption@urn:xmpp:jingle:apps:rtp:1"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/EncryptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The `crypto` element (XEP-0167 / RFC 4568 SDES signaling) describing one SRTP crypto suite: `crypto-suite`, `key-params`, optional `session-params`, and a `tag` identifier. It is the value type carried by `encryption`.

## In the system

`EncryptionPacketExtension` collects instances in a deduplicated list and forwards typed children into it (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/EncryptionPacketExtension.java:53, 68-74, 138-147). Parsing is registered in `JingleIQProvider` under the RTP description namespace (jitsi-xmpp-extensions:.../JingleIQProvider.java:100-105). Grep found no writer in the jicofo or jitsi-videobridge main trees: the Jitsi stack uses DTLS-SRTP (XEP-0320), so this element is the SDES compatibility surface for clients that signal it (docs/04-protocol-reference.md, SRTP profile list at line 111). jitsi-hammer keeps its own copy (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewCryptoPacketExtension.java).

## Behavior notes

1. Element `crypto`, namespace `urn:xmpp:jingle:apps:rtp:1` — the RTP description namespace, not a private one (CryptoPacketExtension.java:35-40).
2. Attributes: `crypto-suite`, `key-params`, `session-params`, `tag` (CryptoPacketExtension.java:45-60). All are opaque strings on the wire.
3. The convenience constructor takes `tag` as an int and converts to string; it skips `session-params` when null, so the attribute is absent rather than empty (CryptoPacketExtension.java:85-101).
4. Equality and hash cover exactly the four attributes, null-safe: two cryptos with equal fields are equal regardless of other stored attributes (CryptoPacketExtension.java:272-315).
5. Per-field comparison helpers (`equalsCryptoSuite`, `equalsKeyParams`, `equalsSessionParams`, `equalsTag`) treat both-null as equal and use `string1.equals` otherwise (CryptoPacketExtension.java:135-141, 175-181, 215-221, 255-261, 272-278). Note the asymmetric null handling: if `string1` is null and `string2` is not, `equalsStrings` throws NPE via `string1.equals` — only both-null is guarded.
6. The dedup in `EncryptionPacketExtension.addCrypto` uses this equality, so a second wire `crypto` element with identical fields is dropped on parse (EncryptionPacketExtension.java:68-74).
7. The generic provider preserves unknown attributes (DefaultPacketExtensionProvider.java:87-97), but equality ignores them (fact 4).

## Rust design

```rust
pub struct Crypto {
    pub crypto_suite: Option<String>,
    pub key_params: Option<String>,
    pub session_params: Option<String>,
    pub tag: Option<String>,
    pub extra: Vec<(String, String)>,
}
```

Derive `PartialEq`/`Hash` on the four named fields only, preserving fact 4 including the dedup consequence. Keep `tag` as a string: the upstream int constructor is a convenience, and the wire value must round-trip verbatim (R-pr-002). Do not parse suite names here; the profile table (docs/04 line 111) belongs to the DTLS/SRTP layer of `crates/bridge`, not the wire model.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: four strings per element, a handful of elements per offer; bounded and cold.
2. Copies: string copies on parse; removable with `Cow` but not worth it on this path.
3-4. No locks, no syscalls.
5. At 10x scale: cost is negligible next to XML tokenization; nothing breaks.
6. Technique: none of S1-S9 or M1-M6 apply (SDES is not used by the Jitsi media plane; this is parse-side compatibility only).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Intern `crypto-suite` values (small enum-style lookup) at parse | Marginal; avoids duplicate strings across crypto lists | low | Checklist item 1: repeated suite names in every offer; only worth it if profiles show up, keep behind a benchmark |

## Tests and fixtures

No dedicated upstream test; per docs/11 section 3.1 rule 2 this is the reason `tests_to_port` is empty. Fixture: extend `jingle/session-initiate.xml` with an `encryption` element holding two `crypto` children, one duplicate, and one with `session-params`; asserts parse dedup (fact 6) and round-trip (R-pr-002).

## Open questions

- The NPE asymmetry in `equalsStrings` (fact 5) is unreachable through `addCrypto` (values come from getters that return null symmetrically). Confirm no other caller passes a non-null second argument with a null first; grep of the repo shows none, unverified elsewhere.
